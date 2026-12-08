//! One active job and one replaceable pending job, without thread-per-query growth.

use std::sync::{Arc, Condvar, Mutex};

struct Pending<T> {
    value: Option<T>,
    closed: bool,
}

/// A single named worker. Submitting while busy replaces the pending request.
/// Dropping cancels pending work and wakes an idle worker. An active handler is
/// allowed to finish independently, so a blocked OS call cannot block UI teardown.
pub struct LatestWorker<T: Send + 'static> {
    state: Arc<(Mutex<Pending<T>>, Condvar)>,
}

impl<T: Send + 'static> LatestWorker<T> {
    pub fn new(
        name: impl Into<String>,
        mut handler: impl FnMut(T) + Send + 'static,
    ) -> std::io::Result<Self> {
        let state = Arc::new((
            Mutex::new(Pending {
                value: None,
                closed: false,
            }),
            Condvar::new(),
        ));
        let worker_state = Arc::clone(&state);
        std::thread::Builder::new()
            .name(name.into())
            .spawn(move || loop {
                let (lock, wake) = &*worker_state;
                let job = {
                    let Ok(mut pending) = lock.lock() else { return };
                    while !pending.closed && pending.value.is_none() {
                        pending = match wake.wait(pending) {
                            Ok(pending) => pending,
                            Err(_) => return,
                        };
                    }
                    if pending.closed {
                        return;
                    }
                    pending.value.take()
                };
                // Release the queue lock before invoking potentially slow platform work.
                if let Some(job) = job {
                    handler(job);
                }
            })?;
        Ok(Self { state })
    }

    pub fn submit(&self, job: T) -> bool {
        let (lock, wake) = &*self.state;
        let Ok(mut pending) = lock.lock() else {
            return false;
        };
        if pending.closed {
            return false;
        }
        pending.value = Some(job);
        wake.notify_one();
        true
    }
}

impl<T: Send + 'static> Drop for LatestWorker<T> {
    fn drop(&mut self) {
        let (lock, wake) = &*self.state;
        // Recover poison so teardown still wakes a worker if submission failed.
        let mut pending = lock.lock().unwrap_or_else(|poison| poison.into_inner());
        pending.closed = true;
        pending.value = None;
        wake.notify_one();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::{channel, Sender};
    use std::time::Duration;

    const WAIT: Duration = Duration::from_secs(5);

    struct ExitSignal(Sender<()>);
    impl Drop for ExitSignal {
        fn drop(&mut self) {
            let _ = self.0.send(());
        }
    }

    #[test]
    fn busy_worker_runs_only_latest_pending_request() {
        let (started_tx, started_rx) = channel();
        let (release_tx, release_rx) = channel();
        let (done_tx, done_rx) = channel();
        let worker = LatestWorker::new("lumen-test-latest", move |value| {
            started_tx.send(value).unwrap();
            if value == 1 {
                release_rx.recv_timeout(WAIT).unwrap();
            }
            done_tx.send(value).unwrap();
        })
        .unwrap();
        assert!(worker.submit(1));
        assert_eq!(started_rx.recv_timeout(WAIT).unwrap(), 1);
        for value in 2..=100 {
            assert!(worker.submit(value));
        }
        release_tx.send(()).unwrap();
        assert_eq!(done_rx.recv_timeout(WAIT).unwrap(), 1);
        assert_eq!(started_rx.recv_timeout(WAIT).unwrap(), 100);
        assert_eq!(done_rx.recv_timeout(WAIT).unwrap(), 100);
        drop(worker);
        assert!(done_rx.recv_timeout(WAIT).is_err());
    }

    #[test]
    fn dropping_idle_worker_releases_handler() {
        let (exit_tx, exit_rx) = channel();
        let signal = ExitSignal(exit_tx);
        let worker = LatestWorker::<()>::new("lumen-test-idle", move |_| {
            let _ = &signal;
        })
        .unwrap();
        drop(worker);
        exit_rx
            .recv_timeout(WAIT)
            .expect("idle worker did not exit");
    }

    #[test]
    fn dropping_busy_worker_does_not_join_and_discards_pending() {
        let (started_tx, started_rx) = channel();
        let (release_tx, release_rx) = channel();
        let (exit_tx, exit_rx) = channel();
        let signal = ExitSignal(exit_tx);
        let worker = LatestWorker::new("lumen-test-drop-busy", move |value| {
            let _ = &signal;
            started_tx.send(value).unwrap();
            release_rx.recv_timeout(WAIT).unwrap();
        })
        .unwrap();
        worker.submit(1);
        assert_eq!(started_rx.recv_timeout(WAIT).unwrap(), 1);
        worker.submit(2);
        drop(worker);
        // Releasing only after drop proves drop did not join the active handler.
        release_tx.send(()).unwrap();
        exit_rx.recv_timeout(WAIT).unwrap();
        assert!(started_rx.recv_timeout(WAIT).is_err());
    }
}
