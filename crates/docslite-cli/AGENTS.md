# AGENTS.md — crates/docslite-cli (`docslite`)

The `docslite` binary: clap derive CLI over `docslite-core` — `insert`,
`insert-many`, `find`, `find-one`, `distinct`, `update`, `update-many`,
`upsert`, `replace-one`, `remove`, `count`, `collections`, `drop`, `export`,
`import`, `compact`. Global `--db <file>` (`-d`) selects the database file; `-`
as a JSON argument reads stdin. `find`/`find-one` take `--sort`, `--skip`,
`--limit`, `--projection`.

## Commands

```bash
cargo run -p docslite-cli -- --db /tmp/x.db.json --help
cargo test -p docslite-cli
```

## Conventions

- Thin clap layer only — no business logic here; it lives in `docslite-core`.
- Diagnostics go to stderr; stdout carries only command output.
- clap owns usage errors (exit 2) and help/version (exit 0); runtime errors
  exit 1.
- Release artifacts are named `cli-docslite-<target>` — keep names in sync with
  CI and `scripts/install.sh`.

## Validation

`cargo test -p docslite-cli` + workspace clippy/fmt clean.
