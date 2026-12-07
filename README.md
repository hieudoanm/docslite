# docslite

[![CI](https://github.com/hieudoanm/docslite/actions/workflows/ci.yaml/badge.svg?branch=master)](https://github.com/hieudoanm/docslite/actions/workflows/ci.yaml?branch=master)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Embedded document database in a single file — a Mongo-ish subset of the MongoDB
API in one Rust binary. No server, no runtime dependencies.

![docslite — insert and query documents from the terminal](assets/demo/gif/demo.gif)

## Install

```sh
./scripts/install-local.sh   # build from this checkout → ~/.local/bin
./scripts/install.sh         # download a prebuilt release binary
```

Or from source:

```sh
cargo build --release
```

## Quick start

```sh
docslite --db app.db.json insert users '{"name":"ada","age":30,"tags":["admin"]}'
docslite --db app.db.json insert users '{"name":"bob","age":25}'
docslite --db app.db.json find users '{"age":{"$gte":26}}'
docslite --db app.db.json update users '{"name":"bob"}' '{"$set":{"city":"HN"},"$inc":{"age":1}}'
docslite --db app.db.json update-many users '{}' '{"$push":{"tags":"active"}}'
docslite --db app.db.json count users
docslite --db app.db.json remove users '{"name":"bob"}'
```

Pass `-` instead of a JSON argument to read it from stdin.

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

## Repository layout

```
crates/                  # docslite-core (lib) + docslite-cli (binary) + docslite-sdk-wasm (@docslite/sdk)
packages/landing/        # Next.js site → GitHub Pages
docs/                    # usage, development, design series (00–12)
assets/                  # branding + demo assets (svg → png via svg-to-png.sh)
scripts/                 # install helpers
```
