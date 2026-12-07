# Contributing to docslite

Thanks for contributing to docslite, an embedded document database: a Mongo-ish
subset of the MongoDB API persisted to a single JSON file, in Rust — usable as a
library or a single static CLI binary.

## Repository layout

- `crates/docslite-core` — the database: query matcher, update operators,
  JSON-file persistence (lib name `docslite`).
- `crates/docslite-cli` — CLI binary `docslite`: clap args + orchestration.
- `docs/` — usage and development notes.
- `scripts/` — install helpers.

## Setup

```bash
git clone https://github.com/hieudoanm/docslite.git
cd docslite
cargo build --release
```

No runtime dependencies. Node 26 + pnpm 12 are needed only for git hooks and
repo tooling.

## Checks

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Or `make ci` for all three.

## Conventions

- `docslite-cli` stays a thin clap layer; logic belongs in `docslite-core`.
- Commit messages follow Conventional Commits (enforced by commitlint).
- Mark known shortcuts with `shortcut: <limit>, <when to upgrade>`.
