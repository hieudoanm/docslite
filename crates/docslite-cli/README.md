# docslite-cli

`docslite` — command-line interface for [`docslite-core`](../docslite-core):
Mongo-ish queries on a single file. Thin clap layer; all logic lives in the core
crate.

## Install

```sh
cargo install --path crates/docslite-cli   # or: ./scripts/install-local.sh
```

Release binaries are published per-target as `cli-docslite-<target>` artifacts
on the repo's GitHub releases.

## Usage

```sh
docslite --db <file> <command> [args]
```

`--db`/`-d` is global and required for database commands. JSON arguments accept
`-` to read from stdin. The conversion/schema utilities are standalone and do
not require `--db`. Diagnostics go to stderr; stdout carries only command
output.

```sh
docslite --db app.docslite insert users '{"name":"ada"}'
docslite --db app.docslite find users '{"age":{"$gte":30}}' --projection '{"name":1}'
docslite --db app.docslite update users '{"name":"ada"}' '{"$set":{"city":"HN"}}'
docslite --db app.docslite export backup.json
docslite --db app.docslite import backup.json

docslite json-to-xml user.json --root user -o user.xml
docslite xml-to-json user.xml -o user.json
docslite schema-generate user.json -o user.schema.json
docslite schema-validate user.schema.json user.json
```

| Command                                             | Notes                                                 |
| --------------------------------------------------- | ----------------------------------------------------- |
| `insert` / `insert-many`                            | print `_id`(s)                                        |
| `find` / `find-one`                                 | `--sort` `--skip` `--limit` `--projection`            |
| `distinct`                                          | sorted unique values of a dotted field                |
| `update` / `update-many` / `upsert` / `replace-one` | print affected count / `_id`                          |
| `remove` / `count` / `collections` / `drop`         |                                                       |
| `export` / `import`                                 | whole-DB JSON, merges by `_id`                        |
| `compact`                                           | rewrites the file (upgrades JSON `.docslite` to redb) |
| `json-to-xml` / `xml-to-json`                       | standalone conversion, no `--db` required             |
| `schema-generate` / `schema-validate`               | standalone JSON Schema utilities                      |

Exit codes: `0` success, `1` runtime error, `2` usage error (missing `--db`, bad
flags — clap owns these).

## Development

```sh
cargo run -p docslite-cli -- --db /tmp/x.db.json --help
cargo test -p docslite-cli
```

Full command reference, query operators, and update operators:
[`docs/usage.md`](../../docs/usage.md).
