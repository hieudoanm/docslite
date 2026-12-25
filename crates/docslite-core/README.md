# docslite-core

Embedded document database — a Mongo-ish subset persisted to a **single file**,
usable as a Rust library (crate name `docslite`). No server, no runtime
dependencies.

```rust
use docslite::{Db, FindOpts};
use serde_json::json;

let mut db = Db::open("app.db.json")?;
let id = db.insert("users", json!({"name": "ada", "age": 30}))?;
db.update_many("users", &json!({"age": {"$gte": 18}}),
               &json!({"$set": {"adult": true}}))?;
let page = db.find_opts("users", &json!({}),
    &FindOpts { sort: vec![("age".into(), false)], skip: 0, limit: Some(10),
                projection: Some(json!({"name": 1})) });
```

## API

| Method                                                                | Purpose                                             |
| --------------------------------------------------------------------- | --------------------------------------------------- |
| `Db::open(path)` / `Db::memory()`                                     | load/create a file-backed or in-memory DB           |
| `insert` / `insert_many`                                              | add documents; `_id` auto-assigned when absent      |
| `find` / `find_opts` / `find_one`                                     | query; `FindOpts { sort, skip, limit, projection }` |
| `distinct`                                                            | sorted unique values of a (dotted) field            |
| `update` / `update_many` / `upsert` / `replace_one`                   | mutations                                           |
| `remove` / `remove_one` / `drop_collection` / `count` / `collections` | deletion + stats                                    |
| `export` / `import` / `compact`                                       | JSON dump/restore, format upgrade                   |
| `json_to_xml` / `xml_to_json`                                         | data-shaped JSON ↔ XML conversion                   |
| `generate_json_schema` / `validate_json_schema`                       | schema inference and structured validation reports  |

## Data utilities

`json_to_xml(value, root)` writes data-shaped XML: object keys become elements,
arrays use repeated `<item>` children, `@` keys become attributes and `#text` is
character data. `xml_to_json` applies the inverse mapping and infers scalar-like
text; `xml_to_json_with_options(xml, false)` preserves strings.
`generate_json_schema` infers draft 2020-12 schemas from sample JSON, and
`validate_json_schema` returns `{"valid": bool, "errors": [...]}` reports. The
XML mapping is intentionally data-shaped and not fully lossless: empty objects,
arrays, strings and nulls all serialize as empty elements.

## Queries

Filters are `serde_json::Value` objects. Field equality is `$eq` shorthand;
dotted paths (`a.b.0.c`) index into nested objects and arrays.

- Comparison:
  `$eq $ne $gt $gte $lt $lte $in $nin $exists $regex $size $all $elemMatch $type`
- Logic: `$and` / `$or` / `$nor` (arrays of sub-filters), `$expr` for
  aggregation-style comparisons (`{"$gt": ["$n", 7]}`)
- Missing fields only match `$ne`, `$nin`, `$exists: false`

## Updates

Update documents are objects whose keys are all `$`-operators:
`$set $setOnInsert $unset $inc $mul $push $addToSet $pull $rename`.

## Storage

- `.docslite` paths → **redb** binary format; anything else → pretty-printed
  JSON. A JSON `.docslite` is read normally and upgraded on next save;
  `compact()` forces it.
- Writes are persisted immediately — temp+rename for JSON, incremental redb
  transactions otherwise.
- Concurrent processes are serialized by an advisory `<file>.lock`; a second
  opener fails fast instead of clobbering.
- Duplicate `_id`s within a collection are rejected on insert.

## Cargo feature `fs` (default)

`fs` gates redb + file locks. Disable it (`default-features = false`) for
`wasm32-unknown-unknown` — only `Db::memory()` is usable there.
`docslite-sdk-wasm` does exactly this.

## Limits

`shortcut:` no indexes (every `find` is a full collection scan), no
transactions, whole-collection rewrite on `remove` in redb — see `shortcut:`
notes in `src/lib.rs` and `docs/usage.md` for the full list.

Full docs: [`docs/usage.md`](../../docs/usage.md),
[`docs/development.md`](../../docs/development.md).
