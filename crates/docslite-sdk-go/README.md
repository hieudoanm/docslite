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

## Usage

```go
db, err := docslite.Open("app.docslite")
if err != nil { panic(err) }
defer db.Close()

id, err := db.Insert("users", map[string]any{"name": "Ada", "age": 36})
docs, err := db.Find("users", map[string]any{"age": map[string]any{"$gte": 30}})

// Package-level data utilities:
xml, err := docslite.JSONToXML(map[string]any{"user": map[string]any{"name": "Ada"}}, "user")
data, err := docslite.XMLToJSON(xml, true)
schema, err := docslite.GenerateJSONSchema(map[string]any{"name": "Ada", "age": 36})
report, err := docslite.ValidateJSONSchema(schema, map[string]any{"name": "Ada", "age": 36})
```

## Commands

```bash
go build ./...
go test ./...
go vet ./...
```

See the root [`AGENTS.md`](../../../AGENTS.md) and
`crates/docslite-core/AGENTS.md`.
