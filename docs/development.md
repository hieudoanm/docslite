# Development

## Layout

Cargo workspace, `resolver = "2"`:

- `crates/docslite-core` — package `docslite-core`, lib name `docslite`.
  Everything lives here: `Db` (open/save/insert/find/update/remove/count),
  `FindOpts`, the query matcher (`matches`, `field_matches`, `op_matches`,
  `path_value`), the update applier (`apply_update`, `set_path`, `unset_path`,
  `ensure_array`), and `value_cmp` for ordering.
- `crates/docslite-cli` — package `docslite-cli`, binary `docslite`. clap
  derive; maps subcommands onto `Db` calls.

## Build & check

```sh
cargo build --release
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
make ci        # fmt-check + clippy + test
```

`rust-toolchain.toml` pins the toolchain (channel 1.100.1 + rustfmt/clippy).

## Conventions

- Errors in core are `io::Result`; the CLI prints `error: ...` to stderr and
  exits 1. clap handles usage errors (exit 2) and `--help`/`--version`.
- stdout carries only command output (ids, counts, JSON arrays).
- Persist via `Db::save`: pretty JSON → `<db>.tmp` → rename onto the db path, so
  readers never see a half-written file.
- Ids: `_id` is kept when the document supplies a string `_id`, otherwise
  `new_id()` mints `<nanos-hex><counter-hex>`.
- Mark deferred work with `shortcut: <limit>, <when to upgrade>`.

## Tests

Unit tests live in `crates/docslite-core/src/lib.rs` (`#[cfg(test)]`): CRUD
round-trip incl. reopen-from-disk, query operators + dot paths + sort/limit, and
update operators. CLI has no tests yet — exercise it via
`cargo run -p docslite-cli -- --db /tmp/x.db.json ...`.
