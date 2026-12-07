# 03 — User stories

- **CLI user**: "I want to seed a demo database from a shell script without
  installing a database server." → `insert` JSON docs into `demo.db.json`,
  commit the file with the repo.
- **Script author**: "I want machine-readable output for `jq`/CI steps." →
  `find`/`count` print plain JSON or integers on stdout; errors go to stderr
  with exit codes.
- **Rust developer**: "I want collections and queries inside my app without an
  async runtime or a socket." → depend on `docslite-core`, call `Db::open` +
  `find`/`update_many`.
- **Small-tool author**: "I want state that survives restarts and is easy to
  inspect." → the whole DB is one JSON file; `cat` it.
- **Migrator**: "I outgrew the file format." → the matcher and update layers are
  storage-agnostic; swap the `Vec<Value>` store for sled/redb behind the same
  `Db` API (see `shortcut:` notes in `lib.rs`).

## Explicitly not served

- Multi-user concurrent access (last writer wins per process; file is
  single-writer).
- Large datasets (every query is a collection scan; every write rewrites the
  file).
- Applications needing transactions across documents.
