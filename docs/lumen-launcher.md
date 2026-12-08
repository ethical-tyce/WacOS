# Lumen launcher for Golden Gate

Golden Gate's Spotlight panel is replaced by a native Rust implementation of the
contributor's Lumen launcher. It runs inside WacOSShell with Win32, Direct2D and
DirectWrite; no Electron runtime, web view, JavaScript or Lumen assets are bundled.
Tahoe, Sequoia and Leopard retain their existing launcher presentation and behavior.

## Using the launcher

Select the Golden Gate theme, then open it through WacOS's existing Spotlight shortcut or menu-bar button. Custom
Spotlight shortcuts in System Settings continue to apply.

The search field is a dark glass capsule, with a separate results surface, featured
best match, labelled result groups and keyboard hints. Empty search offers Apps,
Files, Actions and Clipboard. Ctrl+1/2/3 opens the corresponding category; Ctrl+4
opens WacOS's existing clipboard UI. Up/Down selects, Enter opens, and Escape
clears the query, returns from a category, then closes the launcher. Tab completes
an app name or opens the selected file's native context menu. Ctrl+Enter reveals
files in Finder, and Ctrl+Y opens Quick Look.

| Input | Result |
| --- | --- |
| `apps visual code` | Search applications using multiple words |
| `files homework` | Search filenames and folders |
| `content homework` | Search document contents using Windows Search |
| `settings display` | Search WacOS and Windows settings |
| `web rust language` | Search the web in the default browser |
| `12 inches in cm` | Show `30.48 cm`; Enter copies the answer |
| `180 C in F` | Show a temperature conversion |
| `2^3^2` | Show `512`; exponentiation is right associative |

Prefixes require a space or colon. Bare names such as `settings` still search
for installed apps. Explicit prefixes override the selected browsing category and
its filters. Matching is case/accent insensitive and supports aliases, word
prefixes, initials and abbreviated names. Existing app-usage learning and Dock
bonuses remain in use.

Filename searches retain WacOS's own index, Windows Search fallback and bounded
local-folder fallback. Content searches require Windows Search and its installed
document filters; they do not fall back to misleading filename matches. Web
suggestions retain the existing `spotlight_google` preference and service. Each
provider has one worker and one replaceable pending query; stale replies cannot
replace results for a newer query.

## Port scope

This replaces the launcher surface and core local search/instant-answer behavior.
WacOS continues to provide app discovery, file indexing, native icons, launch and
reveal actions, app-grid arrangement, clipboard, Quick Look and Siri.

Lumen's Electron-specific AI/Lens panels, browser-extension bridge, saved-command
library, snippets, workspaces, reminders, caffeine and advanced file-mutation forms
are not ported by this change. This is not full Lumen feature parity. Existing
Lumen profiles are not imported or modified. The contribution uses the WacOS
repository license; no additional third-party dependencies are introduced.

## Validation

Run `powershell -ExecutionPolicy Bypass -File rust-teste\test-lumen.ps1` for platform-independent query,
ranking, conversion, arithmetic and bounded-worker regression tests. Compile the
shell with `cargo check --manifest-path rust-teste\Cargo.toml -p wacos-shell`.
Build distribution packages using the existing `rust-teste\build-rust.ps1 -Unica`.

For a native render without installing or activating the shell, use the existing
photo mode, for example:

```powershell
WacOSShell --foto=launcher.png --tema=golden --ajuste=idioma=en --painel=spotlight --exemplo
WacOSShell --foto=launcher-math.png --tema=golden --ajuste=idioma=en '--painel=spotlight:12 inches in cm' --exemplo
```

Before release, exercise empty search, app/file/settings/content/web queries,
keyboard navigation, scrolling, category filters, clipboard, Quick Look, focus
restoration and multiple monitors/DPI in Golden Gate on Windows. Compare Tahoe,
Sequoia and Leopard with the base revision to check theme isolation. Photo
mode verifies rendering; it does not verify foreground-window policy or hotkeys.
