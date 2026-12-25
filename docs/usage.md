# Usage

`docslite` stores collections of JSON documents in one file. Files ending in
`.docslite` use a binary redb format; any other extension (or a `.docslite` file
still containing JSON) is stored as a JSON object mapping collection names to
arrays of documents. Every write is persisted immediately (temp file + rename).

## CLI

```sh
docslite --db <file> <command> [args]
```

`--db`/`-d` is global and required for database commands. The conversion and
schema utility commands do not open a database. JSON arguments accept `-` to
read from stdin; conversion inputs may be files, `-`, or inline JSON/XML.

| Command           | Arguments                          | Prints                                                                    |
| ----------------- | ---------------------------------- | ------------------------------------------------------------------------- |
| `insert`          | `<collection> <doc-json>`          | the document `_id`                                                        |
| `insert-many`     | `<collection> <docs-json-array>`   | the `_id`s as a JSON array                                                |
| `find`            | `<collection> [filter-json]`       | matching documents as a JSON array                                        |
| `find-one`        | `<collection> [filter-json]`       | first match or `null`                                                     |
| `distinct`        | `<collection> <field>`             | sorted unique field values                                                |
| `update`          | `<collection> <filter> <update>`   | `1`/`0` (first match only)                                                |
| `update-many`     | `<collection> <filter> <update>`   | number of documents updated                                               |
| `upsert`          | `<collection> <filter> <update>`   | new `_id`, or `updated`                                                   |
| `replace-one`     | `<collection> <filter> <doc-json>` | `1`/`0`                                                                   |
| `remove`          | `<collection> [filter-json]`       | number of documents removed                                               |
| `count`           | `<collection> [filter-json]`       | number of matching documents                                              |
| `collections`     | —                                  | collection names as a JSON array                                          |
| `drop`            | `<collection>`                     | `true`/`false`                                                            |
| `export`          | `[out \| -] [--jsonl]`             | whole DB as JSON; `--jsonl` = one doc per line with `_collection`         |
| `import`          | `<file \| ->`                      | number of documents written (merges by `_id`)                             |
| `compact`         | —                                  | rewrites the file (upgrades JSON `.docslite` to binary)                   |
| `studio`          | `[--port N]` (default 7700)        | local web UI at `http://127.0.0.1:<port>` — browse, query, insert, delete |
| `json-to-xml`     | `<input> [--root name] [-o out]`   | XML document; no database required                                        |
| `xml-to-json`     | `<input> [--no-infer] [-o out]`    | JSON document; no database required                                       |
| `schema-generate` | `<input> [-o out]`                 | draft 2020-12 JSON Schema inferred from the input                         |
| `schema-validate` | `<schema> <document>`              | `{"valid": ..., "errors": [...]}` report                                  |

`find`/`find-one` accept `--sort '{"total": -1}'`, `--skip N`, `--limit N` and
`--projection '{"name": 1}'` (or `'{"secret": 0}'` to exclude).

## JSON/XML conversion

```sh
docslite json-to-xml user.json --root user -o user.xml
docslite xml-to-json user.xml -o user.json
```

Inputs may be file paths, inline JSON/XML, or `-` for stdin. Outputs default to
stdout; use `-o/--output` for a file. The mapping is intended for data-shaped
XML:

- object keys become child elements;
- arrays become repeated `<item>` children inside the array's element;
- keys starting with `@` become XML attributes;
- `#text` becomes character data for mixed-content elements;
- XML input always returns an object keyed by the root element name;
- when converting a single-key object such as `{"user": ...}` with
  `--root user`, that key is treated as the root element rather than nested
  twice.

XML has no native scalar types. `xml-to-json` therefore infers `true`, `false`,
`null` and numeric-looking text as JSON scalars by default; pass `--no-infer` to
keep every attribute and text value as a string. This conversion is not fully
lossless for arbitrary XML or JSON: XML element names must be valid XML names,
empty objects, arrays, strings and nulls all serialize as empty elements,
leading and trailing whitespace in XML text is trimmed, and type inference can
coerce strings that merely look numeric or boolean.

## JSON Schema generation and validation

```sh
docslite schema-generate user.json -o user.schema.json
docslite schema-validate user.schema.json user.json
```

`schema-generate` infers a draft 2020-12 JSON Schema from one JSON document.
Object keys present in the sample are required; array item schemas are merged
across the sample, with mixed shapes represented using `anyOf` where needed.
Generation is inference from one example, not proof of every intended constraint
— review the schema before using it as a contract.

`schema-validate` always exits successfully when both inputs are well-formed and
prints a machine-readable report. Invalid instances have `"valid": false` and an
`errors` array containing JSON Pointer paths and messages. A malformed schema or
input is a runtime error (exit 1).

An omitted or `{}` filter matches every document. A second `docslite` process
cannot open the same file — it fails with a "locked" error while the first is
running (advisory `<file>.lock`). `studio` holds the lock for its lifetime, so
CLI commands on the same file must wait until it exits.

## Documents and `_id`

Documents must be JSON objects. On insert, `_id` is taken from the document if
present (string), otherwise a unique id is generated. Duplicate `_id`s within a
collection are rejected.

## Query operators

Equality on a field is the shorthand for `$eq`. A filter object may mix field
conditions and the logical operators `$and`, `$or`, `$nor` (each takes an array
of sub-filters).

| Operator                  | Matches                                                                                                |
| ------------------------- | ------------------------------------------------------------------------------------------------------ |
| `$eq`                     | field equals the value                                                                                 |
| `$ne`                     | field does not equal the value                                                                         |
| `$gt` `$gte` `$lt` `$lte` | numeric/string ordering                                                                                |
| `$in` `$nin`              | field is / is not in the given array                                                                   |
| `$exists`                 | field presence (`true`/`false`)                                                                        |
| `$regex`                  | string field matches the regex pattern                                                                 |
| `$size`                   | array field length equals the number                                                                   |
| `$all`                    | array field contains every given value                                                                 |
| `$elemMatch`              | array has an element matching a filter                                                                 |
| `$type`                   | BSON-ish type name (`string`, `number`, `int`, `double`, `bool`, `object`, `array`, `null`, `missing`) |

Field paths are dotted: `customer.city`, and numeric segments index arrays:
`items.0.qty`. Missing fields only match `$ne`, `$nin`, `$exists: false`.

```json
{"customer.city": "HN", "total": {"$gte": 100, "$lt": 500}}
{"$or": [{"status": "paid"}, {"total": {"$gt": 1000}}]}
{"items.0.sku": "a"}
```

`$regex` accepts a sibling `$options` string (`i` case-insensitive, `m`
multiline, `s` dot-all, `x` ignore whitespace). `$expr` takes an
aggregation-style expression: `{"$expr": {"$gt": ["$n", 7]}}` with
`$eq/$ne/$gt/$gte/$lt/$lte` over `"$path"` or literal operands, plus
`$and`/`$or`/`$not`.

`find` in the library additionally supports
`FindOpts { sort, skip, limit, projection }` — see `docs/development.md`.

## Update operators

`update`/`update-many` take an object whose keys are all `$`-operators:

| Operator       | Effect                                                                  |
| -------------- | ----------------------------------------------------------------------- |
| `$set`         | set fields (dotted paths create missing parents)                        |
| `$setOnInsert` | like `$set`, but only on upsert-inserted docs                           |
| `$unset`       | remove fields                                                           |
| `$inc`         | add a number to a field (missing = 0)                                   |
| `$mul`         | multiply a numeric field                                                |
| `$push`        | append a value to an array field                                        |
| `$addToSet`    | append only if the value isn't already present                          |
| `$pull`        | remove array elements equal to a value or matching a `{"$gt": n}` query |
| `$rename`      | rename a field (errors if the target exists)                            |

```sh
docslite --db app.db.json update users '{"name":"bob"}' \
  '{"$set":{"city":"HN"},"$inc":{"age":1},"$push":{"tags":"vip"}}'
```

## Library

```rust
use docslite::{Db, FindOpts, generate_json_schema, json_to_xml, validate_json_schema, xml_to_json};
use serde_json::json;

let mut db = Db::open("app.db.json")?;

let id = db.insert("users", json!({"name": "ada", "age": 30}))?;
db.update_many("users", &json!({"age": {"$gte": 18}}),
               &json!({"$set": {"adult": true}}))?;
let page = db.find_opts("users", &json!({}),
    &FindOpts { sort: vec![("age".into(), false)], skip: 0, limit: Some(10),
                projection: Some(json!({"name": 1})) });
let n = db.remove("users", &json!({"name": "ada"}))?;

// Standalone utilities are available from the same crate:
let xml = json_to_xml(&json!({"user": {"name": "ada"}}), "user")?;
let back = xml_to_json(&xml)?;
let schema = generate_json_schema(&json!({"name": "ada", "age": 30}));
let report = validate_json_schema(&schema, &json!({"name": "ada", "age": 30}))?;
```

## Limits

Whole-file rewrite per mutation, full collection scan per query, no transactions
or indexes — see `shortcut:` notes in `crates/docslite-core/src/lib.rs`.
