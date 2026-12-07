# docslite-core

Embedded document database: a Mongo-ish subset persisted to a single file —
binary redb for `.docslite` paths, JSON for anything else. See the workspace
[README](../../README.md) and [docs/usage.md](../../docs/usage.md).

## API

- `Db::open(path)` — load (or create) the database file.
- `insert` / `insert_many` — add documents; returns `_id`(s).
- `find` / `find_opts` — query with `FindOpts { sort, skip, limit }`.
- `update` (first match) / `update_many` — `$set`/`$unset`/`$inc`/`$push`.
- `remove` / `remove_one`, `count`, `collections`.

Query filters support `$eq $ne $gt $gte $lt $lte $in $nin $exists $regex`,
`$and`/`$or`/`$nor`, and dotted paths (`a.b.0.c`).
