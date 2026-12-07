# AGENTS.md

Guide for coding agents working in this repository.

## Overview

`docslite` is an embedded document database — a Mongo-ish subset persisted to a
single file (binary redb for `.docslite`, JSON otherwise), usable as a Rust
library (`docslite-core`, lib name `docslite`) or CLI (`docslite-cli`, binary
`docslite`). Single static binary, no server or runtime dependencies.

## Commands

```sh
cargo build --release                 # binary: target/release/docslite
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
make build|release|run|test|clippy|fmt|ci|install|clean
./scripts/install-local.sh            # install to ~/.local/bin
```

Git hooks (installed by `pnpm install` via `prepare`): `.husky/pre-commit` runs
lint-staged, `.husky/commit-msg` runs commitlint (Conventional Commits).

## Structure

Cargo workspace (`resolver = "2"`, `workspace.package` MIT):

- `crates/docslite-core` — package `docslite-core`, lib name `docslite`. The
  whole database: `Db` (open/insert/find/update/remove/count), `FindOpts`
  (sort/skip/limit), the query matcher (operators, `$and`/`$or`/ `$nor`,
  dot-paths) and the update applier (`$set`/`$unset`/`$inc`/`$push`).
  Persistence is one file, written via temp+rename: redb binary for `.docslite`
  paths, pretty-printed JSON otherwise (JSON `.docslite` files are read and
  upgraded on the next save; `compact` forces it).
- `crates/docslite-cli` — package `docslite-cli`, binary `docslite`. clap derive
  (`Cli`/`Commands`), `--db <file>` global flag, one variant per subcommand.
- `packages/landing/` — Next.js 16 static-export site (own AGENTS.md); deployed
  to GitHub Pages at `https://hieudoanm.github.io/docslite/`.
- `docs/` — `usage.md`, `development.md`, and the numbered design series
  (`00-overview.md` … `12-operations.md`, indexed by `docs/README.md`).

## Conventions

- Keep crates lean; `docslite-cli` is a thin clap layer — all logic lives in
  `docslite-core`.
- Documents are `serde_json::Value` objects; `_id` is auto-assigned on insert
  when absent.
- Errors are `io::Result` in the core; the CLI maps them to exit 1 and prints to
  stderr. clap owns usage errors (exit 2) and help/version.
- Diagnostics go to stderr; stdout carries only command output.
- Known limits are marked `shortcut: <limit>, <when to upgrade>` — e.g.
  whole-file rewrite per mutation, no indexes, no transactions.
- Tests: `#[cfg(test)]` modules in `docslite-core` cover the matcher, update
  operators and the open→mutate→reopen persistence round-trip.
- Update `README.md` and `docs/` when behaviour changes.

## CI

Jobs: `cli-quality` (fmt+clippy+test on ubuntu), `cli-audit` (cargo-audit),
`cli-build` (release matrix macos arm64/x86_64, ubuntu, windows;
`cli-docslite-<target>` artifacts), `landing-build`/`landing-deploy` (GitHub
Pages from `packages/landing`, base path `/docslite/`), `release` (pushes to
`master` recreate the `latest` GitHub release from RELEASE.md).
