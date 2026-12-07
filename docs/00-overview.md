# 00 — Overview

`docslite` is an embedded document database: a Mongo-ish subset of the MongoDB
API persisted to a single JSON file, shipped as one small Rust binary and a Rust
library.

It exists for the gap between "a JSON file I edit by hand" and "a MongoDB server
I have to run". Applications that need collections, queries and updates — but
not replication, sharding or a daemon — get a database whose entire state is a
file they can diff, back up and commit.

## Shape

- `docslite-core` — the engine: collections of JSON documents, a query matcher
  (operators + logical combinators + dotted paths), update operators, and
  JSON-file persistence with atomic writes.
- `docslite-cli` — the `docslite` binary: insert, find, update, update-many,
  remove, count against a `--db` file.
- `packages/landing` — the marketing/docs site on GitHub Pages.

## Non-goals

See [01-requirements.md](01-requirements.md). Short version: no server process,
no network protocol, no indexes, no multi-document transactions, no horizontal
scale.
