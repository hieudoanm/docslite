---
title: Documentation
order: 0
---

# docslite documentation

`docslite` is an embedded document database — a Mongo-ish subset that lives in a
**single file**. No server, no runtime dependencies: one Rust binary for the
CLI, a Rust crate for embedding, a WASM package for the browser.

```bash
docslite --db app.docslite insert users '{"name":"ada","age":30}'
docslite --db app.docslite find users '{"age":{"$gte":18}}'
```

## Quick start

```bash
# prebuilt binary (macOS, Linux, Windows)
curl -fsSL https://github.com/hieudoanm/docslite/raw/master/scripts/install.sh | bash

# or from source
cargo install --git https://github.com/hieudoanm/docslite docslite-cli

# or a local web UI over the same file
docslite --db app.docslite studio
```

See [Getting started](guide/getting-started.md) for the full walkthrough.

## Guides

- **[Getting started](guide/getting-started.md)** — install, first commands,
  file formats.
- **[Commands](guide/commands.md)** — every CLI subcommand and flag.
- **[Querying](guide/querying.md)** — filter operators, dotted paths, `$expr`,
  sort/skip/limit/projection.
- **[Updating](guide/updating.md)** — update operators, upsert, replace, remove.
- **[Studio](guide/studio.md)** — the local web UI.
- **[Storage](guide/storage.md)** — `.docslite` binary vs JSON, locking,
  export/import, `compact`.

## Project

- **[Architecture](project/architecture.md)** — the Cargo workspace, the redb
  backend, the `fs` feature, and how to develop `docslite` itself.
- **[WASM SDK](project/wasm.md)** — `@docslite/wasm` for browser and Node.
