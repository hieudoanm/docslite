# Docslite Desktop

A native document-database browser for [`docslite`](../../../../README.md)
files, built with [Rune](https://github.com/anomalyco/rune) + rune-kit — the
desktop counterpart to `docslite studio`.

## Features

- **Open / New** — browse `.docslite` (binary redb) and `.json` database files
  via native panels, or pass a path on the command line.
- **Collections sidebar** — every collection with its document count.
- **Query bar** — filter documents with docslite's query syntax
  (`{"age": {"$gt": 30}}`, `$and`/`$or`, dotted paths); empty matches all.
- **Documents table** — virtualised, sortable, resizable columns derived from
  the union of document keys; click a row to load it.
- **JSON editor** — full-document editing with syntax highlighting; save via
  `replace_one` (`_id` is immutable and restored on save), delete with a
  confirmation dialog, insert empty documents.
- Shortcuts: ⌘O open, ⌘N new database, ⌘R refresh.

## Development

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo run -- ./demo.docslite
```

`./scripts/install-local.sh` builds a release `.app` (real dock icon from
`assets/branding/svg/logo.svg`), installs it to `/Applications` and launches it.
From the repo root, `./scripts/install-local.sh --desktop` does the same.

## Screenshots

`scripts/screenshot.py` launches the app (optionally with
`--db/--collection/--filter` arguments), finds its window via the CoreGraphics
window list and writes a PNG — used for `screenshots/`:

```sh
uv run --with pyobjc-framework-Quartz python3 scripts/screenshot.py \
    screenshots/02-collection.png --db demo.docslite --collection users
```

Requires macOS Screen Recording permission for the host terminal.
