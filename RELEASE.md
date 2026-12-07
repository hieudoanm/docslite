## docslite — latest build

Embedded document database in a single JSON file — a Mongo-ish subset of the
MongoDB API in one Rust binary. No server, no runtime dependencies.

### Download

| Platform            | Asset                                     |
| ------------------- | ----------------------------------------- |
| Linux x86_64        | `cli-docslite-x86_64-unknown-linux-gnu`   |
| macOS Apple Silicon | `cli-docslite-aarch64-apple-darwin`       |
| macOS Intel         | `cli-docslite-x86_64-apple-darwin`        |
| Windows x86_64      | `cli-docslite-x86_64-pc-windows-msvc.exe` |

No runtime dependencies.

### Quick start

```sh
docslite --db app.db.json insert users '{"name":"ada","age":30}'
docslite --db app.db.json find users '{"age":{"$gte":18}}'
```

### Documentation

- [README](https://github.com/hieudoanm/docslite#readme)
- [Usage](https://github.com/hieudoanm/docslite/blob/master/docs/usage.md)
