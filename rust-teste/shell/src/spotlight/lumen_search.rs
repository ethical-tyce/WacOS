//! Golden Gate Lumen search; other themes retain Spotlight's original providers and grouping.
use super::*;

/// ADO's shared helper initializes COM without balancing it. Lumen reuses its
/// file worker, so balance both the successful preflight and ADO's STA init on
/// every query, including provider errors. An incompatible apartment fails the
/// preflight before calling ADO and follows the caller's existing fallback.
fn consulta_index(sql: &str, on_path: &mut dyn FnMut(&str) -> bool) -> Result<i32> {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?; }
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe {
                CoUninitialize(); // comum::ado::consulta's same-apartment init (S_FALSE)
                CoUninitialize(); // successful preflight above
            }
        }
    }
    let _apartment = Apartment;
    comum::ado::consulta(sql, on_path)
}

pub(super) fn rebuild() {
    let st = s();
    st.res.clear();
    st.rows.clear();
    st.can_more.clear();
    st.sel = -1;
    st.scroll = 0.0;
    let parsed = launcher_query(&st.query);
    let scope = parsed.scope;
    let search_text = parsed.text.to_string();
    let q = fold(&search_text);
    if st.query.trim().is_empty() {
        if mode_panel() {
            build_mode();
        } else if liquid::golden() && st.mode == 0 {
            // macOS 27: com o campo vazio, a lista mostra os modos com os atalhos à direita
            for k in 0..4 {
                let mut m = row("", -1, RowType::Mode);
                m.sect = k;
                st.rows.push(m);
            }
        }
        return;
    }
    if q.is_empty() {
        let hint = tr_pick("Digite para pesquisar nesta categoria", "Type to search this category");
        st.rows.push(row(&hint, -1, RowType::Head));
        return;
    }
    let mut apps_r: Vec<Res> = Vec::new();
    with_dados(|d| {
        for a in &d.apps {
            if liquid::golden() && !mode_allows(Kind::App) {
                break;
            }
            let mut sc = score(&a.name, &q);
            if !a.words.is_empty() && sc < 95 {
                // apelido: "settings" acha o Ajustes do Sistema
                let pos = a.words.match_indices(q.as_str()).map(|m| m.0).find(|&p| p == 0 || a.words.as_bytes()[p - 1] == b' ');
                if pos.is_some() {
                    sc = 95;
                }
            }
            if sc == 0 || !chip_allows(Kind::App, &a.name) {
                continue;
            }
            if sc == 80 {
                sc = 90; // começo de uma palavra do nome vale quase o começo do nome
            }
            apps_r.push(res(Kind::App, &a.name, &a.parsing, "", sc + learned_bonus(a, &q) + dock_bonus(a)));
        }
    });
    let mut set_r: Vec<Res> = Vec::new();
    for (name, words, id) in SETTINGS {
        let mut sc = score(&tr(name), &q);
        if sc == 0 {
            sc = score(name, &q);
        }
        if sc == 0 && q.chars().count() >= 3 && fold(words).contains(&q) {
            sc = 40;
        }
        if sc > 0 && (!liquid::golden() || mode_allows(Kind::Setting)) {
            set_r.push(res(Kind::Setting, &tr(name), id, "", sc));
        }
    }
    if q.chars().count() >= 2 {
        // ajustes e ferramentas do Windows; o que já é um app com esse nome não repete
        let ja_app: BTreeSet<String> = apps_r.iter().map(|a| fold(&a.name)).collect();
        with_dados(|d| {
            for w in &d.win_items {
                let mut sc = score(&w.pt, &q).max(score(&w.en, &q));
                if sc < 55 && palavras_casam(&w.busca, &q) {
                    sc = 55;
                }
                if sc == 0 || (liquid::golden() && !mode_allows(Kind::Setting)) || (q.chars().count() < 3 && sc < 70) {
                    continue;
                }
                if ja_app.contains(&fold(&w.en)) || ja_app.contains(&fold(&w.pt)) {
                    continue;
                }
                set_r.push(res(Kind::Setting, &tr_pick(&w.pt, &w.en), &w.target, "", sc));
            }
        });
    }
    let by_score = |a: &Res, b: &Res| b.score.cmp(&a.score).then(a.name.chars().count().cmp(&b.name.chars().count()));
    apps_r.sort_by(by_score);
    set_r.sort_by(by_score);
    // melhor resultado: a conta; senão o de maior nota (o app ganha no empate e de pasta/arquivo com nota parecida)
    let mut groups: Vec<(String, Vec<Res>)> = Vec::new();
    let mut top: Option<Res> = None;
    let answer = if liquid::golden() {
        (scope == Scope::All).then(|| lumen::instant_answer(&search_text)).flatten()
    } else { calculate(&st.query) };
    if let Some(c) = answer {
        st.calc = c.clone();
        top = Some(res(Kind::Calc, &c, &c, &st.query.clone(), 0));
    } else {
        let mut best: Option<&Res> = None;
        let mut best_score = 0;
        for (k, v) in [&apps_r, &set_r, &st.files].iter().enumerate() {
            let bonus = [25, 5, 0][k];
            if let Some(f) = v.iter().find(|r| !liquid::golden() || (mode_allows(r.kind) && chip_allows(r.kind, &r.name))) {
                if f.score + bonus > best_score {
                    best = Some(f);
                    best_score = f.score + bonus;
                }
            }
        }
        if let Some(b) = best.filter(|b| b.score >= 50) {
            top = Some(b.clone());
        }
    }
    if let Some(t) = &top {
        if !mode_allows(t.kind) || !chip_allows(t.kind, &t.name) {
            top = None;
        }
    }
    let files = st.files.clone();
    let mut take = |v: &[Res], k: Kind, max: usize, groups: &mut Vec<(String, Vec<Res>)>| {
        if !mode_allows(k) {
            return;
        }
        let max = if st.more.contains(&(k as i32)) { 200 } else { max };
        let mut o = Vec::new();
        for r in v {
            if r.kind != k || !chip_allows(r.kind, &r.name) {
                continue;
            }
            if top.as_ref().is_some_and(|t| r.kind == t.kind && r.target == t.target) {
                continue;
            }
            if o.len() >= max {
                st.can_more.insert(k as i32);
                break;
            }
            o.push(r.clone());
        }
        if !o.is_empty() {
            groups.push((section(k), o));
        }
    };
    if let Some(t) = &top {
        groups.push((tr("Melhor Resultado"), vec![t.clone()]));
    }
    take(&apps_r, Kind::App, 5, &mut groups);
    take(&set_r, Kind::Setting, 5, &mut groups);
    for k in [Kind::Doc, Kind::Folder, Kind::Image, Kind::Media, Kind::Other] {
        take(&files, k, if k == Kind::Image { 14 } else { 4 }, &mut groups);
    }
    if (st.mode == 0 || scope == Scope::Web) && matches!(scope, Scope::All | Scope::Web) && !search_text.is_empty() {
        let mut web = vec![res(Kind::Web, &format!("{}{}”", tr("Pesquisar no Google por “"), search_text), &search_text, "", 0)];
        let fq = fold(&search_text);
        let sf = fold(&st.sugg_for);
        if sf == fq || (!st.sugg_for.is_empty() && fq.starts_with(&sf)) {
            for sg in st.sugg.clone() {
                let fs = fold(&sg);
                if fs == fq || (fq.len() > sf.len() && !fs.starts_with(&fq)) {
                    continue;
                }
                web.push(res(Kind::Web, &sg, &sg, "", 0));
                if web.len() >= 5 {
                    break;
                }
            }
        }
        if scope == Scope::All && siri::pronta() {
            groups.push(("Siri".into(), vec![res(Kind::Ai, &format!("{}{}”", tr("Perguntar à Siri: “"), st.query), &st.query.clone(), "", 0)]));
        }
        groups.push((tr("Sugestões do Google"), web));
    }
    // Lumen: one best match card followed by labelled result groups.
    let flat = false; // Lumen keeps a best match card and labelled result groups.
    for (g, (head, list)) in groups.into_iter().enumerate() {
        let card = top.is_some() && g == 0 && !flat;
        let tiles = !flat && head == section(Kind::Image);
        if !card && !flat {
            let mut hr = row(&head, -1, RowType::Head);
            hr.sect = KINDS.iter().take(7).find(|k| section(**k) == head).map(|k| *k as i32).unwrap_or(-1);
            st.rows.push(hr);
        }
        for r in list {
            push_res(r, if card { RowType::Card } else if tiles { RowType::Tile } else { RowType::Row });
        }
    }
    st.sel = st.rows.iter().position(|r| r.res >= 0).map(|x| x as i32).unwrap_or(-1);
    let pedidos: Vec<(Res, i32)> = st.rows.iter().filter(|r| r.res >= 0).take(16).map(|r| (st.res[r.res as usize].clone(), if r.ty == RowType::Tile { 160 } else { 64 })).collect();
    for (r, px) in pedidos {
        request_icon(&r, px);
    }
}

pub(super) fn search_files(gen: i32, q: String) {
    let parsed = launcher_query(&q);
    if !parsed.allows_files() || parsed.text.chars().count() < 2 || gen != GEN.load(Ordering::Relaxed) {
        return;
    }
    let content = parsed.scope == Scope::Content;
    let q = parsed.text.to_string();
    let fq = fold(&q);
    let mut out: Vec<Res> = Vec::new();
    if !content && indice::ready() {
        let mut hits = Vec::new();
        indice::search(&fq, 60, || gen != GEN.load(Ordering::Relaxed), &mut hits);
        for h in hits {
            if h.name.to_lowercase().ends_with(".lnk") {
                continue; // atalhos: os apps já aparecem
            }
            let detail = h.path.rsplit_once('\\').map(|x| x.0.to_string()).unwrap_or_default();
            out.push(Res { kind: kind_of(&h.path, h.dir), name: h.name, target: h.path, detail, score: h.score });
        }
        let b = Box::into_raw(Box::new(out));
        if gen != GEN.load(Ordering::Relaxed) || !post(WM_SP_FILES, gen as usize, b as isize) {
            unsafe { drop(Box::from_raw(b)) };
        }
        return;
    }
    if !shell::foto() {
        // índice ainda sendo feito: o do Windows Search
        let predicate = if content {
            // FREETEXT accepts plain text; only the SQL literal needs escaping.
            format!("FREETEXT(System.Search.Contents, '{}')", q.replace('\'', "''"))
        } else {
            format!("System.FileName LIKE '%{}%'", comum::ado::like_escape(&q))
        };
        let sql = format!("SELECT TOP 60 System.ItemUrl, System.ItemNameDisplay FROM SystemIndex WHERE {predicate} AND System.FileExtension <> '.lnk' ORDER BY System.DateModified DESC");
        let mut achou = Vec::new();
        let r = consulta_index(&sql, &mut |p: &str| {
            let low = p.to_lowercase();
            if !low.contains("\\appdata\\") && !low.contains("\\$recycle.bin") {
                if let Ok(md) = std::fs::metadata(p) {
                    let name = p.rsplit('\\').next().unwrap_or(p).to_string();
                    let detail = p.rsplit_once('\\').map(|x| x.0.to_string()).unwrap_or_default();
                    achou.push(Res { kind: kind_of(p, md.is_dir()), score: if content { 60 } else { score(&name, &fq) }, name, target: p.to_string(), detail });
                }
            }
            gen == GEN.load(Ordering::Relaxed)
        });
        if r.is_ok() {
            achou.sort_by(|a, b| b.score.cmp(&a.score));
            let b = Box::into_raw(Box::new(achou));
            if gen != GEN.load(Ordering::Relaxed) || !post(WM_SP_FILES, gen as usize, b as isize) {
                unsafe { drop(Box::from_raw(b)) };
            }
            return;
        }
    }
    // A filename walk cannot answer a document-content query honestly.
    if content {
        let b = Box::into_raw(Box::new(out));
        if gen != GEN.load(Ordering::Relaxed) || !post(WM_SP_FILES, gen as usize, b as isize) {
            unsafe { drop(Box::from_raw(b)) };
        }
        return;
    }
    let dirs = [&FOLDERID_Desktop, &FOLDERID_Documents, &FOLDERID_Downloads, &FOLDERID_Pictures, &FOLDERID_Music, &FOLDERID_Videos];
    let mut stack: Vec<(String, i32)> = dirs.iter().map(|id| (menubar::known_folder(id), 0)).filter(|d| !d.0.is_empty()).collect();
    let mut visitados = 0;
    while let Some((d, depth)) = stack.pop() {
        if gen != GEN.load(Ordering::Relaxed) || out.len() >= 60 || visitados > 20000 {
            break;
        }
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            if liquid::golden() && (gen != GEN.load(Ordering::Relaxed) || out.len() >= 60 || visitados >= 20000) {
                break;
            }
            visitados += 1;
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') || name.eq_ignore_ascii_case("desktop.ini") {
                continue;
            }
            let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
            let path = format!("{d}\\{name}");
            let sc = score(&name, &fq);
            if sc > 0 && !name.to_lowercase().ends_with(".lnk") {
                out.push(Res { kind: kind_of(&path, is_dir), name, target: path.clone(), detail: d.clone(), score: sc });
            }
            if is_dir && depth < 3 {
                stack.push((path, depth + 1));
            }
        }
    }
    out.sort_by(|a, b| b.score.cmp(&a.score));
    out.truncate(60);
    if gen != GEN.load(Ordering::Relaxed) {
        return;
    }
    if shell::foto() {
        s().files = out;
        return;
    }
    let b = Box::into_raw(Box::new(out));
    if !post(WM_SP_FILES, gen as usize, b as isize) {
        unsafe { drop(Box::from_raw(b)) };
    }
}
