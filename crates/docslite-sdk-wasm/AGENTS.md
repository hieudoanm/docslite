# AGENTS.md — crates/docslite-sdk-wasm (`@docslite/sdk`)

`wasm-bindgen` exports of `docslite-core` for browser/Node use
(`wasm32-unknown-unknown`). Also a pnpm workspace package (`@docslite/sdk`)
whose generated `pkg/` is gitignored and built via `make build-wasm`.

`wasm32-unknown-unknown` has no filesystem and `redb`/`fs4` don't compile for
it, so this crate depends on `docslite-core` with `default-features = false`
(the `fs` feature off): the SDK keeps one in-memory `Db` (`Db::memory()`).
`open(seed_json)` creates it — pass a docslite JSON export to seed, `""` for
empty — and `export()` returns the JSON to persist. File-backed `.docslite`
databases are not reachable from the browser; use `export`/`import` to move
data.

## Commands

```bash
make build-wasm    # cargo build + wasm-bindgen -> pkg/ (gitignored)
pnpm --filter @docslite/sdk run build:wasm
cargo check -p docslite-sdk-wasm --target wasm32-unknown-unknown
```

## Conventions

- Exports return `JsValue` strings holding serialized JSON — consumers
  `JSON.parse` them. Errors come back as `{"error": "..."}`, not throws.
- Keep the public surface thin — all query/update logic stays in
  `docslite-core`; new core ops need a one-line export here to be reachable.

## Validation

`cargo check -p docslite-sdk-wasm --target wasm32-unknown-unknown` plus
`cargo clippy --all-targets -- -D warnings` on the host target.
