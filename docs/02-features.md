# 02 — Features

## CLI (`docslite`)

| Command                               | Arguments                        | Result                    |
| ------------------------------------- | -------------------------------- | ------------------------- |
| `insert`                              | `<collection> <doc>`             | prints the document `_id` |
| `find`                                | `<collection> [filter]`          | JSON array of matches     |
| `update`                              | `<collection> <filter> <update>` | `1`/`0`, first match only |
| `update-many`                         | `<collection> <filter> <update>` | count of updated docs     |
| `remove`                              | `<collection> [filter]`          | count of removed docs     |
| `count`                               | `<collection> [filter]`          | count of matches          |
| `json-to-xml` / `xml-to-json`         | `<input>`                        | standalone conversion     |
| `schema-generate` / `schema-validate` | `<input>` / `<schema> <doc>`     | JSON Schema utilities     |

`--db <file>` / `-d` is a global flag required by database commands. Any JSON
argument accepts `-` to read from stdin. Conversion and schema commands are
standalone. Empty or `{}` filter matches all documents.

## Query language

- Operators: `$eq` (default), `$ne`, `$gt`, `$gte`, `$lt`, `$lte`, `$in`,
  `$nin`, `$exists`, `$regex`.
- Logical: `$and`, `$or`, `$nor` over arrays of sub-filters.
- Paths: dotted (`customer.city`) with numeric array indices (`items.0.qty`).

## Update language

`$set`, `$unset`, `$inc`, `$push` — all accept dotted paths and create missing
intermediate objects.

## Library (`docslite-core`)

`Db::open`, `insert`/`insert_many`, `find`/`find_opts` (sort, skip, limit),
`update`/`update_many`, `remove`/`remove_one`, `count`, `collections`, plus
`parse_doc`/`obj` helpers, plus standalone `json_to_xml`/`xml_to_json` and
`generate_json_schema`/`validate_json_schema` utilities.

## Persistence

One pretty-printed JSON file: `{ "<collection>": [ <doc>, ... ] }`. Writes go to
`<db>.tmp` then rename — readers never see a partial file. `_id` is preserved
when supplied, otherwise generated.
