---
title: Commands
order: 2
---

# Commands

`--db`/`-d` is global. JSON arguments accept `-` to read from stdin.

| Command       | Arguments                          | Prints                                                                    |
| ------------- | ---------------------------------- | ------------------------------------------------------------------------- |
| `insert`      | `<collection> <doc-json>`          | the document `_id`                                                        |
| `insert-many` | `<collection> <docs-json-array>`   | the `_id`s as a JSON array                                                |
| `find`        | `<collection> [filter-json]`       | matching documents as a JSON array                                        |
| `find-one`    | `<collection> [filter-json]`       | first match or `null`                                                     |
| `distinct`    | `<collection> <field>`             | sorted unique field values                                                |
| `update`      | `<collection> <filter> <update>`   | `1`/`0` (first match only)                                                |
| `update-many` | `<collection> <filter> <update>`   | number of documents updated                                               |
| `upsert`      | `<collection> <filter> <update>`   | new `_id`, or `updated`                                                   |
| `replace-one` | `<collection> <filter> <doc-json>` | `1`/`0`                                                                   |
| `remove`      | `<collection> [filter-json]`       | number of documents removed                                               |
| `count`       | `<collection> [filter-json]`       | number of matching documents                                              |
| `collections` | —                                  | collection names as a JSON array                                          |
| `drop`        | `<collection>`                     | `true`/`false`                                                            |
| `export`      | `[out \| -] [--jsonl]`             | whole DB as JSON; `--jsonl` = one doc per line with `_collection`         |
| `import`      | `<file \| ->`                      | number of documents written (merges by `_id`)                             |
| `compact`     | —                                  | rewrites the file (upgrades JSON `.docslite` to binary)                   |
| `studio`      | `[--port N]` (default 7700)        | local web UI at `http://127.0.0.1:<port>` — browse, query, insert, delete |

`find`/`find-one` accept `--sort '{"total": -1}'`, `--skip N`, `--limit N` and
`--projection '{"name": 1}'` (or `'{"secret": 0}'` to exclude).

An omitted or `{}` filter matches every document. A second `docslite` process
cannot open the same file — it fails with a "locked" error while the first is
running (advisory `<file>.lock`). `studio` holds the lock for its lifetime, so
CLI commands on the same file must wait until it exits.

See [Querying](querying.md) for the filter language and [Updating](updating.md)
for the update operators.
