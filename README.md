# docslite

[![CI](https://github.com/hieudoanm/docslite/actions/workflows/ci-cli.yaml/badge.svg?branch=master)](https://github.com/hieudoanm/docslite/actions/workflows/ci-cli.yaml?branch=master)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Topics: `database`, `embedded-database`, `document-store`, `mongodb`, `rust`,
`cli`, `wasm`, `sdk`

![docslite — embedded document database](assets/branding/png/og.png)

**Live site & docs:** <https://hieudoanm.github.io/docslite/>

![docslite — insert and query documents from the terminal](assets/demo/gif/demo.gif)

docslite is an embedded document database in a single file — a Mongo-ish subset
of the MongoDB API in one Rust binary. No server, no runtime dependencies. It
ships as a CLI, a Rust library, and SDKs for Node.js/React, Python and Go.

## Table of Contents

- [Features](#features)
- [Get Started](#get-started)
- [Usage](#usage)
- [Storage format](#storage-format)
- [SDKs](#sdks)
- [As a library](#as-a-library)
- [Development](#development)
- [License](#license)

## Features

- **Mongo-ish queries** — equality shorthand plus
  `$eq`/`$ne`/`$gt`/`$gte`/`$lt`/`$lte`, `$in`/`$nin`, `$exists`, `$regex` (with
  `$options`), `$size`, `$all`, `$elemMatch`, `$type`, dotted field paths into
  nested objects and arrays, and `$and`/`$or`/`$nor`/`$expr` composition
- **Full update language** — `$set`, `$unset`, `$inc`, `$mul`, `$push`,
  `$addToSet`, `$pull`, `$rename`, `$setOnInsert`, plus `update`, `update-many`,
  `upsert` and `replace-one`
- **Single-file storage** — pretty-printed JSON by default, compact binary
  (redb) for `.docslite` paths; JSON `.docslite` files upgrade automatically
- **Studio UI** — `docslite studio` serves a local web UI (browse, query,
  insert, delete) on `http://127.0.0.1:7700`
- **Import/export** — whole-database JSON or JSONL dumps, merge-by-`_id` imports
- **Data utilities** — JSON ↔ XML conversion plus JSON Schema generation and
  validation
- **One static binary** — no server, no daemon, no runtime dependencies
- **Four front-ends** — CLI, Rust library (`docslite-core`), WASM
  (`@docslite/sdk`), Python (`docslite-sdk`) and Go (cgo) SDKs
- **Advisory file lock** — a second process cannot open the same database while
  one is running

## Get Started

### From a release binary

```sh
./scripts/install.sh   # latest release binary → ~/.local/bin
```

Prebuilt binaries for Linux, macOS (arm64 + x86_64) and Windows, plus the WASM
bundle and Python/Go SDKs, are attached to
[releases](https://github.com/hieudoanm/docslite/releases) — see
[RELEASE.md](RELEASE.md) for the full asset list.

### From source

```sh
git clone https://github.com/hieudoanm/docslite.git
cd docslite
cargo build --release   # binary: target/release/docslite
```

Or install from your local checkout:

```sh
./scripts/install-local.sh
```

## Usage

```sh
docslite --db app.db.json insert users '{"name":"ada","age":30,"tags":["admin"]}'
docslite --db app.db.json insert users '{"name":"bob","age":25}'
docslite --db app.db.json find users '{"age":{"$gte":26}}'
docslite --db app.db.json update users '{"name":"bob"}' '{"$set":{"city":"HN"},"$inc":{"age":1}}'
docslite --db app.db.json update-many users '{}' '{"$push":{"tags":"active"}}'
docslite --db app.db.json count users
docslite --db app.db.json remove users '{"name":"bob"}'

# Standalone data utilities (no --db needed)
docslite json-to-xml user.json --root user -o user.xml
docslite xml-to-json user.xml -o user.json
docslite schema-generate user.json -o user.schema.json
docslite schema-validate user.schema.json user.json
```

Pass `-` instead of a JSON argument to read it from stdin.

`--db`/`-d` is global and required for database commands; the conversion and
schema utility commands are standalone. `find`/`find-one` accept `--sort`,
`--skip`, `--limit` and `--projection`. Full command and operator reference:
[docs/usage.md](docs/usage.md).

| Command           | Arguments                        | Prints                             |
| ----------------- | -------------------------------- | ---------------------------------- |
| `insert`          | `<collection> <doc-json>`        | the document `_id`                 |
| `insert-many`     | `<collection> <docs-json-array>` | the `_id`s as a JSON array         |
| `find`            | `<collection> [filter-json]`     | matching documents as JSON         |
| `find-one`        | `<collection> [filter-json]`     | first match or `null`              |
| `distinct`        | `<collection> <field>`           | sorted unique values               |
| `update`          | `<collection> <filter> <update>` | `1`/`0` (first match)              |
| `update-many`     | `<collection> <filter> <update>` | number updated                     |
| `upsert`          | `<collection> <filter> <update>` | new `_id`, or `updated`            |
| `replace-one`     | `<collection> <filter> <doc>`    | `1`/`0`                            |
| `remove`          | `<collection> [filter-json]`     | number removed                     |
| `count`           | `<collection> [filter-json]`     | number of matches                  |
| `collections`     | —                                | collection names                   |
| `drop`            | `<collection>`                   | `true`/`false`                     |
| `export`          | `[out \| -] [--jsonl]`           | whole DB as JSON / JSONL           |
| `import`          | `<file \| ->`                    | documents written (merge `_id`)    |
| `compact`         | —                                | rewrites the file                  |
| `studio`          | `[--port N]`                     | local web UI on `:7700`            |
| `json-to-xml`     | `<input> [--root name] [-o out]` | XML document (no `--db` needed)    |
| `xml-to-json`     | `<input> [--no-infer] [-o out]`  | JSON document (no `--db` needed)   |
| `schema-generate` | `<input> [-o out]`               | inferred JSON Schema (no `--db`)   |
| `schema-validate` | `<schema> <document>`            | JSON validation report (no `--db`) |

## Storage format

Databases are stored as pretty-printed JSON by default, or as a compact binary
(redb) format when the path ends in `.docslite` — JSON `.docslite` files are
upgraded on the next write, and `docslite compact` forces the upgrade.

## SDKs

| Language           | Package                | Install                                                                                                    |
| ------------------ | ---------------------- | ---------------------------------------------------------------------------------------------------------- |
| Node.js / browsers | `@docslite/sdk` (WASM) | `npm i https://github.com/hieudoanm/docslite/releases/latest/download/docslite-sdk-wasm-latest.tar.gz`     |
| Python 3.11+       | `docslite-sdk` (PyO3)  | `pip install https://github.com/hieudoanm/docslite/releases/latest/download/docslite-sdk-py-latest.tar.gz` |
| Go                 | `docslite` (cgo)       | `go get github.com/hieudoanm/docslite/crates/docslite-sdk-go/go` + `go generate`                           |

Runnable examples for each SDK — including REST API servers — live in
[`examples/`](examples/README.md), and step-by-step tutorials are in the
[blog](https://hieudoanm.github.io/docslite/blog/).

## As a library

```rust
use docslite::{Db, FindOpts};
use serde_json::json;

let mut db = Db::open("app.db.json")?;
let id = db.insert("users", json!({"name": "ada", "age": 30}))?;
let adults = db.find("users", &json!({"age": {"$gte": 18}}));
```

See [docs/usage.md](docs/usage.md) for the full query/update reference and
[docs/development.md](docs/development.md) for building and layout.

## Development

```sh
cargo build --release          # binary: target/release/docslite
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
make build|release|run|test|clippy|fmt|ci|install|clean
```

The workspace: `docslite-core` (the whole database — `Db`, query matcher, update
applier, redb/JSON persistence), `docslite-cli` (thin clap layer), and
`docslite-sdk-{wasm,py,go}`.

## Repository layout

```
crates/                  # docslite-core (lib) + docslite-cli (binary)
                         # + docslite-sdk-{wasm,py,go} (@docslite/sdk, docslite-sdk, Go cgo)
examples/                # runnable Node/React/Python/Go apps mirroring the blog tutorials
packages/landing/        # Next.js site → GitHub Pages
docs/                    # usage, development, design series (00–12)
assets/                  # branding + demo assets (svg → png via svg-to-png.sh)
scripts/                 # install helpers
```

## License

[MIT](LICENSE) © hieudoanm
