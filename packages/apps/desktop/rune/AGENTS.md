# AGENTS.md — Docslite Desktop

Native document-database browser for `docslite` files — the Rune/rune-kit
counterpart to `docslite studio` (the web UI). MongoDB-Compass-style layout:
collections sidebar, filterable document table, JSON document editor.

## Structure

- `src/model.rs` — pure doc → columns/cells/pretty helpers (no rune, no I/O)
- `src/state.rs` — `State`: `Db` handle, collections, query results,
  `TableState`, `TextEdit`s, notices/errors, delete-confirm plumbing; all
  actions
- `src/theme.rs` — Linear palette via `Kit::from_palette_focus` (shared with the
  sibling rune apps)
- `src/view.rs` — top bar, sidebar, query bar, documents `Table`, `CodeEditor`
  JSON pane, delete `Dialog`, status line
- `src/main.rs` — thin `AppSpec` entry; positional args
  `<db> [collection] [filter-json]` deep-link into a collection view (used by
  `scripts/screenshot.py` for deterministic captures)
- `tests/` — `model.rs` (pure) + `state.rs` (real `Db` on tempfiles)
- `screenshots/` — captured app states (`scripts/screenshot.py`)
- `e2e/` — end-to-end capture: `e2e/capture.py` launches the app through its
  deep-link scenarios per theme (`RUNE_THEME=light|dark`, see `ThemeMode` in
  `state.rs`), asserts the window appears, and writes numbered screenshots under
  `e2e/screenshots/{light,dark}/`

## Conventions

- Standalone crate `docslite-compass`, **excluded from the root Cargo
  workspace** (`exclude` in root `Cargo.toml`) — Rune is git-pinned at `be1ddc9`
  and the app carries its own `Cargo.lock`, like open.csv/open.md.
- rune-kit features: `syntax`, `code-editor`, `table`, `shell-layout`.
- `docslite-core` is consumed as a path dependency; the lib name is `docslite`
  (import `docslite::Db`, not `docslite_core`).
- Documents are `serde_json::Value` objects; `_id` is immutable — the editor
  forces the stored id back on save (`model::with_stored_id`).
- Table columns are the ordered union of top-level keys across the current
  result set (`_id` first, capped at `MAX_DATA_COLUMNS + 1`); wider docs are
  edited in the JSON pane. Sorting reorders `s.docs` ourselves in `sort_docs` —
  `TableState` only owns the sort indicator.
- Queries are capped at `MAX_DOCS` (500); the filter bar takes a JSON object
  (empty = all) via `docslite::parse_doc`.
- `Db` writes go through `docslite-core`'s temp+rename / redb transactions — the
  app never touches the file directly.
- No inline `#[cfg(test)]`; tests live in `tests/`.

## Commands

```sh
cargo build && cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt -- --check
cargo run -- path/to/file.docslite   # or .json
./scripts/package-app.sh             # stage .app with dock icon
uv run --with pyobjc-framework-Quartz python3 e2e/capture.py
                                      # e2e: window assert + screenshots/videos
./scripts/install-local.sh           # package + install to /Applications + launch
uv run --with pyobjc-framework-Quartz python3 scripts/screenshot.py OUT.png \
    [--db PATH] [--collection NAME] [--filter JSON]
                                      # window capture → screenshots/ (needs
                                      # Screen Recording permission)
```

## Validation

`cargo test` (18 tests), `cargo clippy --all-targets -- -D warnings` and
`cargo fmt -- --check` all clean; `scripts/install-local.sh` produces and
launches `Docslite Desktop.app`.
