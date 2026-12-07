---
title: Getting started
order: 1
---

# Getting started

## Install

Pick whichever fits your machine — all of them produce the same `docslite`
binary.

```bash
# prebuilt release binary (macOS arm64/x86_64, Linux, Windows)
curl -fsSL https://github.com/hieudoanm/docslite/raw/master/scripts/install.sh | bash

# from source (needs Rust)
cargo install --git https://github.com/hieudoanm/docslite docslite-cli

# or build the workspace yourself
git clone https://github.com/hieudoanm/docslite && cd docslite
cargo build --release   # binary: target/release/docslite
```

Prebuilt `cli-docslite-<target>` artifacts are also attached to each
[GitHub release](https://github.com/hieudoanm/docslite/releases).

## Your first database

`--db` (or `-d`) selects the database file; it is created on first write. Files
ending in `.docslite` use the compact binary format — anything else is stored as
JSON.

```bash
docslite --db app.docslite insert users '{"name":"ada","age":30}'
# 18eefd7e27ce74f80

docslite --db app.docslite insert users '{"name":"minh","age":24,"city":"SG"}'
# 18eefd7e2affb7b80

docslite --db app.docslite find users '{"age":{"$gte":18}}'
# [ { "_id": "...", "age": 24, "city": "SG", "name": "minh" }, ... ]
```

Every command prints JSON (or a scalar) on stdout; errors go to stderr with exit
code `1`, usage errors exit `2`.

## Reading JSON from stdin

Any argument that takes JSON accepts `-` to read from stdin — handy for piping:

```bash
cat users.json | docslite --db app.docslite insert-many users -
docslite --db app.docslite export - | jq '.users | length'
```

## Next steps

- [Commands](commands.md) — the full subcommand reference.
- [Querying](querying.md) — every filter operator and path syntax.
- [Studio](studio.md) — browse the file in a browser instead of the terminal.
