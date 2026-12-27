# crates/ — docslite Rust workspace

The Rust workspace behind docslite — the documentation engine core plus its Go,
Python and wasm SDK surfaces.

Members of the root Cargo workspace. Clients (CLI, desktop, extensions, landing)
never reimplement shared logic — they consume these crates.

| Crate                                     | Kind                | Purpose                                                        |
| ----------------------------------------- | ------------------- | -------------------------------------------------------------- |
| [`docslite-cli`](docslite-cli/)           | binary (`docslite`) | Command-line interface for docslite                            |
| [`docslite-core`](docslite-core/)         | library             | Embedded document database: Mongo-ish queries on a single file |
| [`docslite-sdk-go`](docslite-sdk-go/)     | library             | C ABI for docslite-core, consumed by the Go SDK via cgo        |
| [`docslite-sdk-py`](docslite-sdk-py/)     | library             | Python bindings (PyO3) for docslite-core                       |
| [`docslite-sdk-wasm`](docslite-sdk-wasm/) | library             | WebAssembly bindings for the docslite core library             |

## Layering

```
docslite-cli      ──┐
docslite-sdk-go   ──┤
docslite-sdk-py   ──┼─▶ docslite-core
docslite-sdk-wasm ──┘  (plus transitive dependents)
```

`docslite-core` owns the shared logic; consumers stay thin shells over it.

## Commands

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo run -p docslite-cli   # run the CLI
```

The Rune desktop app under `packages/apps/desktop/rune` is deliberately
**excluded** from this workspace — it pins the Rune framework by git revision
and carries its own lockfile.
