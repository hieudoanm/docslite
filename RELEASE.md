## docslite — latest build

Embedded document database in a single file — a Mongo-ish subset of the MongoDB
API in one Rust binary, plus SDKs for Node.js/React, Python and Go. No server,
no runtime dependencies.

### CLI binaries

| Platform            | Asset                                      |
| ------------------- | ------------------------------------------ |
| Linux x86_64        | `cli-docslite-x86_64-unknown-linux-gnu`    |
| Linux ARM64         | `cli-docslite-aarch64-unknown-linux-gnu`   |
| macOS Apple Silicon | `cli-docslite-aarch64-apple-darwin`        |
| macOS Intel         | `cli-docslite-x86_64-apple-darwin`         |
| Windows x86_64      | `cli-docslite-x86_64-pc-windows-msvc.exe`  |
| Windows ARM64       | `cli-docslite-aarch64-pc-windows-msvc.exe` |

```sh
chmod +x cli-docslite-* && ./cli-docslite-aarch64-apple-darwin --help
```

Or install straight from the repo:

```sh
./scripts/install.sh    # latest release binary → ~/.local/bin
```

### SDKs

**Node.js / browsers** — `@docslite/sdk` (WASM, works in Node and the browser):

```sh
npm i https://github.com/hieudoanm/docslite/releases/latest/download/docslite-sdk-wasm-latest.tar.gz
# assets: docslite-sdk-wasm-latest.tar.gz (npm pack), docslite-sdk-wasm-latest.zip (pkg/ for bundlers)
```

**Python 3.11+** — `docslite-sdk` (PyO3 extension; builds from source, needs a
Rust toolchain):

```sh
pip install https://github.com/hieudoanm/docslite/releases/latest/download/docslite-sdk-py-latest.tar.gz
```

**Go** — `docslite` (cgo bindings over `libdocslite_sdk_go-<target>.a`):

```sh
go get github.com/hieudoanm/docslite/crates/docslite-sdk-go/go
go generate ./...   # fetches the staticlib for your platform from this release
```

Staticlib assets:
`libdocslite_sdk_go-{aarch64-apple-darwin,x86_64-apple-darwin,x86_64-unknown-linux-gnu,aarch64-unknown-linux-gnu,x86_64-pc-windows-gnu}.a`

### Quick start

```sh
docslite --db app.docslite insert users '{"name":"ada","age":30}'
docslite --db app.docslite find users '{"age":{"$gte":18}}'
```

`.docslite` files use a compact binary format; other extensions stay
pretty-printed JSON.

### Examples & tutorials

Runnable apps (including REST API servers) in
[`examples/`](https://github.com/hieudoanm/docslite/tree/master/examples), and
step-by-step blog posts for React, Node, Python and Go on the
[site](https://hieudoanm.github.io/docslite/blog/).

### Documentation

- [README](https://github.com/hieudoanm/docslite#readme)
- [Usage](https://github.com/hieudoanm/docslite/blob/master/docs/usage.md)
- [Downloads](https://hieudoanm.github.io/docslite/downloads/)
