# docslite example — Go

Todo REST API on the cgo bindings in `crates/docslite-sdk-go/go`. File-backed
`todos.docslite`, stdlib `net/http` only.

```bash
go generate ./...   # in ../../crates/docslite-sdk-go/go — fetches the staticlib
go run .           # :3000
```

See `../README.md` for the other examples.
