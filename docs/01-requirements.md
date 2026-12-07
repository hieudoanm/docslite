# 01 — Requirements

## Goals

- Store collections of arbitrary JSON documents in one file.
- Support the MongoDB operations people actually use daily: insert, equality +
  range + set-membership queries, logical combinators, dotted-path access, field
  updates (`$set`/`$unset`/`$inc`/`$push`), delete, count, sort/skip/limit.
- Be usable two ways: as a Rust library (`docslite-core`) and as a CLI.
- Be a single static binary with zero runtime dependencies.
- Never corrupt the database file on crash (atomic writes).
- Be small enough to read and audit end-to-end.

## Non-goals

- A server, wire protocol, drivers or replication.
- Indexes, aggregation pipeline, transactions, change streams.
- Multi-process concurrent writers (single-writer file model).
- Performance parity with MongoDB — this is a local-first tool, not a server
  replacement at scale.

## Constraints

- Dependencies stay minimal: `serde_json`, `regex`, `clap`.
- The on-disk format is plain JSON — human-readable, diffable, no magic.
