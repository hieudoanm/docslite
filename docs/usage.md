# Usage

`docslite` stores collections of JSON documents in one file. Files ending in
`.docslite` use a binary redb format; any other extension (or a `.docslite` file
still containing JSON) is stored as a JSON object mapping collection names to
arrays of documents. Every write is persisted immediately (temp file + rename).

## CLI

```sh
docslite --db <file> <command> [args]
```

`--db`/`-d` is global. JSON arguments accept `-` to read from stdin.

| Command       | Arguments                        | Prints                                                  |
| ------------- | -------------------------------- | ------------------------------------------------------- |
| `insert`      | `<collection> <doc-json>`        | the document `_id`                                      |
| `find`        | `<collection> [filter-json]`     | matching documents as a JSON array                      |
| `update`      | `<collection> <filter> <update>` | `1`/`0` (first match only)                              |
| `update-many` | `<collection> <filter> <update>` | number of documents updated                             |
| `remove`      | `<collection> [filter-json]`     | number of documents removed                             |
| `count`       | `<collection> [filter-json]`     | number of matching documents                            |
| `compact`     | —                                | rewrites the file (upgrades JSON `.docslite` to binary) |

An omitted or `{}` filter matches every document.

## Documents and `_id`

Documents must be JSON objects. On insert, `_id` is taken from the document if
present (string), otherwise a unique id is generated.

## Query operators

Equality on a field is the shorthand for `$eq`. A filter object may mix field
conditions and the logical operators `$and`, `$or`, `$nor` (each takes an array
of sub-filters).

| Operator                  | Matches                                |
| ------------------------- | -------------------------------------- |
| `$eq`                     | field equals the value                 |
| `$ne`                     | field does not equal the value         |
| `$gt` `$gte` `$lt` `$lte` | numeric/string ordering                |
| `$in` `$nin`              | field is / is not in the given array   |
| `$exists`                 | field presence (`true`/`false`)        |
| `$regex`                  | string field matches the regex pattern |

Field paths are dotted: `customer.city`, and numeric segments index arrays:
`items.0.qty`. Missing fields only match `$ne`, `$nin`, `$exists: false`.

```json
{"customer.city": "HN", "total": {"$gte": 100, "$lt": 500}}
{"$or": [{"status": "paid"}, {"total": {"$gt": 1000}}]}
{"items.0.sku": "a"}
```

`find` in the library additionally supports `FindOpts { sort, skip, limit }` —
see `docs/development.md`.

## Update operators

`update`/`update-many` take an object whose keys are all `$`-operators:

| Operator | Effect                                           |
| -------- | ------------------------------------------------ |
| `$set`   | set fields (dotted paths create missing parents) |
| `$unset` | remove fields                                    |
| `$inc`   | add a number to a field (missing = 0)            |
| `$push`  | append a value to an array field                 |

```sh
docslite --db app.db.json update users '{"name":"bob"}' \
  '{"$set":{"city":"HN"},"$inc":{"age":1},"$push":{"tags":"vip"}}'
```

## Library

```rust
use docslite::{Db, FindOpts};
use serde_json::json;

let mut db = Db::open("app.db.json")?;

let id = db.insert("users", json!({"name": "ada", "age": 30}))?;
db.update_many("users", &json!({"age": {"$gte": 18}}),
               &json!({"$set": {"adult": true}}))?;
let page = db.find_opts("users", &json!({}),
    &FindOpts { sort: vec![("age".into(), false)], skip: 0, limit: Some(10) });
let n = db.remove("users", &json!({"name": "ada"}))?;
```

## Limits

Whole-file rewrite per mutation, full collection scan per query, no transactions
or indexes — see `shortcut:` notes in `crates/docslite-core/src/lib.rs`.
