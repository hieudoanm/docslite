# Development

## Layout

Cargo workspace, `resolver = "2"`:

- `crates/docslite-core` — package `docslite-core`, lib name `docslite`.
  Everything lives here: `Db` (open/memory/save/insert/find/update/remove/
  count + find_one/distinct/drop_collection/replace_one/upsert/export/import),
  `FindOpts`, the query matcher (`matches`, `field_matches`, `op_matches`,
  `eval_expr`, `path_value`), the update applier (`apply_update`, `set_path`,
  `unset_path`, `ensure_array`, `array_slot`), and `value_cmp` for ordering. The
  `fs` feature (default) gates the file backend: redb binary format, advisory
  `<file>.lock`, and incremental per-collection saves. Build with
  `--no-default-features` for `Db::memory()` only (wasm).
- `crates/docslite-cli` — package `docslite-cli`, binary `docslite`. clap
  derive; maps subcommands onto `Db` calls.
- `crates/docslite-sdk-wasm` — package `docslite-sdk-wasm`, pnpm
  `@docslite/sdk`. wasm-bindgen exports over `Db::memory()`; `make build-wasm` →
  `pkg/`.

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
round-trip incl. reopen-from-disk, query operators + dot paths + sort/limit,
update operators, duplicate `_id` rejection, binary-format round-trip and
JSON→binary upgrade. CLI has no tests yet — exercise it via
`cargo run -p docslite-cli -- --db /tmp/x.docslite ...`.
