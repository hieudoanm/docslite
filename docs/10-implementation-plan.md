# 10 — Implementation plan

## Done

- [x] `docslite-core`: `Db` with open/save, insert(+many), find(+opts),
      update(+many), remove(+one), count, collections.
- [x] Query matcher: 10 field operators, `$and`/`$or`/`$nor`, dotted paths,
      array indices, `value_cmp` ordering, sort/skip/limit.
- [x] Update applier: `$set`/`$unset`/`$inc`/`$push` with parent creation.
- [x] Atomic persistence: pretty JSON → `.tmp` → rename.
- [x] `docslite-cli`: clap CLI, stdin via `-`, `--version`/`--help`.
- [x] Repo scaffold matching sibling repos (CI, husky, Makefile, install
      scripts, docs).
- [x] `packages/landing`: Next.js static site + downloads page + GitHub Pages
      deploy jobs.

## Next (candidate)

- Indexes for hot fields (in-memory map rebuilt on open/save).
- `update` pipeline-style or upsert (`$setOnInsert`).
- Real page-format storage (sled/redb) behind the same `Db` API.
- Multi-document transactions (batch mutation + single save already gives crash
  atomicity per call).
- WASM build of `docslite-core` for browser tooling.
