# 09 — Testing strategy

## Rust

Unit tests live in `#[cfg(test)]` modules inside
`crates/docslite-core/src/lib.rs` (house convention: per-crate unit tests
in-module):

- `crud_roundtrip` — insert/find/update_many/remove_one/count, then reopen from
  disk to prove persistence.
- `query_operators_and_dot_paths` — `$gte`, `$gt`, `$in`, `$exists`, `$regex`,
  `$or`, dotted paths, array indices, sort + limit.
- `update_operators` — `$set`/`$unset`/`$push` on nested paths.

Temporary db files go to `std::env::temp_dir()` with `new_id()` names and are
removed after each test.

Gates (CI `cli-quality`): `cargo fmt --check`,
`cargo clippy --workspace --all-targets -- -D warnings`,
`cargo test --workspace`. `cli-audit` runs cargo-audit on dependencies.

## Landing

vitest + Testing Library, jsdom; 80% line/function/branch coverage thresholds
via `@vitest/coverage-v8`. Component tests cover the molecules (byte-identical
across repos) and the app pages (home sections, downloads assets, sitemap
entries, error pages).

## Manual smoke

```sh
cargo run -p docslite-cli -- --db /tmp/x.db.json insert users '{"a":1}'
cargo run -p docslite-cli -- --db /tmp/x.db.json find users
```

The landing page demos are verified by regenerating terminal output from the
real binary when CLI output changes.
