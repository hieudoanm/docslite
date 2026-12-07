# 05 — Data model

## On-disk format

The database is one file. A path ending in `.docslite` is stored in a binary
redb format — a single `docs` table keyed by `"<collection>\u{1}<index>"` with
each document as compact JSON. Any other path (and `.docslite` files still
containing JSON) uses the legacy JSON object:

```json
{
  "users": [
    { "_id": "18eef8f4e43e5ec00", "name": "ada", "age": 30 }
  ],
  "orders": [ ... ]
}
```

- Top-level keys are collection names; values are arrays of documents.
- Documents must be JSON objects (`insert` rejects anything else).
- Key order is not significant; `serde_json::Map` sorts keys.
- The JSON file is pretty-printed; it is meant to be human-readable.
- A JSON `.docslite` is read normally and rewritten as binary on the next save;
  `docslite --db <file> compact` forces the conversion.
- Redb writes are incremental: only collections touched since the last save are
  rewritten inside one write transaction (removing a document rewrites its whole
  collection, since indices shift).

## `_id`

- If the inserted document has a string `_id`, it is kept — duplicates within
  the same collection are rejected with an error.
- Otherwise `new_id()` mints `<unix-nanos-hex><counter-hex>` — unique within a
  process, effectively unique across processes.

## Values and paths

- Field access uses dotted paths: `a.b.c`; numeric segments index arrays:
  `items.0.qty`.
- Missing fields compare as absent: they match `$ne`, `$nin`, `$exists: false`,
  and never match `$eq`/`$gt`/etc.
- Ordering (`$gt`…, sort) uses `value_cmp`: numbers numerically, then by type
  rank (null < bool < number < string < array < object), strings and bools
  natively, complex values by serialized form.
- `$regex` uses the `regex` crate (Rust regex syntax, not Mongo's PCRE).

## Consistency model

Single writer per `Db` instance; every mutation is immediately persisted.
Concurrent access is serialized by an advisory `<file>.lock` (flock/fcntl): a
second process opening the same database fails fast with a "locked" error
instead of clobbering. In-process, don't open two `Db`s on one file — the lock
is process-scoped, and the second open's writes would still overwrite the
first's in-memory view on save.
