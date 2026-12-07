# 08 — Tech stack

## Runtime

- **Rust** (pinned via `rust-toolchain.toml`, channel 1.100.1, rustfmt + clippy
  components).
- Edition 2021, workspace `resolver = "2"`, MIT license.

## Dependencies (docslite-core)

| Crate        | Version  | Why                                             |
| ------------ | -------- | ----------------------------------------------- |
| `serde_json` | =1.0.157 | documents are `Value`; the whole storage format |
| `regex`      | =1.13.2  | `$regex` operator                               |

## Dependencies (docslite-cli)

| Crate           | Version  | Why                                         |
| --------------- | -------- | ------------------------------------------- |
| `clap` (derive) | =4.6.10  | argument parsing, help, version, exit codes |
| `serde_json`    | =1.0.157 | printing find results                       |

Exact-version pins match the sibling-repo convention (`=` in Cargo.toml).

## Site

- Next.js 16 App Router, `output: "export"` static site, Tailwind CSS v4,
  DaisyUI 5, React 19, vitest + Testing Library, pnpm 12 workspace, turbo,
  husky + commitlint + lint-staged, prettier.

## Why these choices

- `serde_json::Value` over typed documents: Mongo's schemaless model maps
  directly; users keep arbitrary shapes.
- Whole-file JSON over a page format: the format is the feature — inspectable,
  diffable, zero tooling. `shortcut:` comments mark where to upgrade (sled/redb)
  when size demands it.
- clap over hand-rolled argv: usage errors and `--help` for free.
