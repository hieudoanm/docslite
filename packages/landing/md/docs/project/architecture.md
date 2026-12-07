---
title: Architecture
order: 10
---

# Architecture

A Cargo workspace with three crates:

| Crate               | Package         | Purpose                                                     |
| ------------------- | --------------- | ----------------------------------------------------------- |
| `docslite-core`     | `docslite-core` | the engine — lib name `docslite`                            |
| `docslite-cli`      | `docslite-cli`  | the `docslite` binary (clap) + `studio` web UI              |
| `docslite-sdk-wasm` | `@docslite/sdk` | wasm-bindgen SDK for browser/Node (see [WASM SDK](wasm.md)) |

`packages/landing` is the Next.js static site you are reading.

## Core

`Db` owns a `BTreeMap<String, Vec<Value>>` of collections plus, on the `fs`
feature (default on), an open redb handle, a dirty-set of touched collections,
and an advisory lock file. All query logic — the matcher (`$eq`…`$expr`, dotted
paths, `$and`/`$or`/`$nor`), `FindOpts` (sort/skip/limit/projection) and the
update applier (`$set`…`$setOnInsert`) — is plain functions over
`serde_json::Value`; nothing touches storage until `save()`.

## Storage

`.docslite` paths open a redb `Database` kept alive on the `Db`. Saves are
incremental: only dirty collections are rewritten inside one write transaction,
using `"<collection>\u{1}<idx:012>"` keys so a collection can be deleted with a
single range operation. JSON paths keep the original temp+rename writer.
`compact()` forces a full rewrite in the target format.

The `fs` cargo feature gates redb + fs4 + `std::fs` — `docslite-sdk-wasm` builds
with `default-features = false` and only gets `Db::memory()`.

## CLI

A thin clap layer: one `Commands` variant per subcommand, JSON in/out on stdio,
exit codes `0`/`1`/`2`. `studio` is the only long-running command — a std-only
HTTP server (`src/studio.rs`) plus one embedded HTML page (`src/studio.html`),
no framework.

## Developing

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
make build-wasm   # in crates/docslite-sdk-wasm, regenerates pkg/
```

Unit tests live in `docslite-core/src/lib.rs` (`#[cfg(test)]`); the wasm crate
is verified by building `pkg/` and exercising it from Node.
