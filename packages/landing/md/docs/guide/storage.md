---
title: Storage
order: 6
---

# Storage

## File formats

The `--db` path picks the format by extension:

- **`*.docslite`** → binary format backed by
  [redb](https://github.com/cberner/redb), a single-file ACID key-value store.
  Documents are stored as compact JSON values under `"<collection>\u{1}<index>"`
  keys.
- **anything else** → pretty-printed JSON (`{"collection": [doc, ...]}`),
  human-readable and diff-friendly.

A JSON file named `*.docslite` is read normally and **upgraded to binary on the
next save**; `docslite --db file.docslite compact` forces the conversion without
touching data.

## Writes

Every mutation is persisted immediately — temp-file + rename for JSON,
incremental redb transactions for binary (only the collections you touched are
rewritten). There is no WAL to replay and no checkpoint step.

## Locking

A second `docslite` process cannot open the same file: an advisory `<file>.lock`
sibling is held for the process lifetime and the second opener fails fast
instead of clobbering. `studio` holds the lock until it exits.

!!! warning Don't open the same file twice inside one process — the lock is
process-scoped, and the second `Db`'s writes would overwrite the first's
in-memory view on save.

## Export / import

```bash
docslite --db app.docslite export backup.json          # whole DB as JSON
docslite --db app.docslite export - | jq '.users'      # stdout, pipe anywhere
docslite --db app.docslite export words.jsonl --jsonl  # one doc per line
```

`--jsonl` writes one document per line with a `"_collection"` field added —
handy for pipelines (the linguae words dataset is built this way).

`import` merges by `_id`: existing documents are replaced, new ones inserted. It
reads a file or `-` for stdin.

## Limits

`shortcut:` every `find` is a full collection scan — there are no indexes yet.
`remove` rewrites its whole collection inside redb (indices shift). Transactions
span a single mutation, not multiple commands.
