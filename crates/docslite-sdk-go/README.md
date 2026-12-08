# docslite-sdk-go

Go SDK bindings for docslite — cgo bindings over `libdocslite_sdk_go-<target>.a`
static libraries. Enables Go programs to use the docslite embedded document
database.

## Purpose

`docslite-sdk-go` provides Go bindings for the docslite embedded document
database, a Mongo-ish subset persisted to a single file:

- cgo bindings over platform-specific staticlib archives
- Go idiomatic API over the Rust core
- No server, no runtime dependencies

## Install

```sh
go get github.com/hieudoanm/docslite/crates/docslite-sdk-go/go
go generate ./...   # fetches the staticlib for your platform from the release
```

## Staticlib assets

`libdocslite_sdk_go-{aarch64-apple-darwin,x86_64-apple-darwin,x86_64-unknown-linux-gnu,aarch64-unknown-linux-gnu,x86_64-pc-windows-gnu}.a`

## Commands

```bash
go build ./...
go test ./...
go vet ./...
```

See the root [`AGENTS.md`](../../../AGENTS.md) and
`crates/docslite-core/AGENTS.md`.
