# 04 — Architecture

## Workspace

```
docslite/
├── Cargo.toml              # workspace: members = crates/*
├── crates/
│   ├── docslite-core/      # package docslite-core, lib name `docslite`
│   │   └── src/lib.rs      # Db, FindOpts, matcher, update applier, tests
│   └── docslite-cli/       # package docslite-cli, bin `docslite`
│       └── src/main.rs     # clap derive: Cli + Commands
├── packages/landing/       # Next.js static site → GitHub Pages
└── docs/                   # this directory
```

Dependency direction is one-way: `docslite-cli` → `docslite-core`. Nothing in
core knows the CLI exists.

## Core modules (all in `lib.rs`)

| Area    | Items                                                                                                |
| ------- | ---------------------------------------------------------------------------------------------------- |
| Storage | `Db { path, collections: BTreeMap<String, Vec<Value>> }`, `open`, `save`                             |
| CRUD    | `insert`, `insert_many`, `update`, `update_many`, `remove`, `remove_one`, `count`, `collections`     |
| Query   | `find`, `find_opts`, `FindOpts`, `matches`, `field_matches`, `op_matches`, `path_value`, `value_cmp` |
| Update  | `apply_update`, `set_path`, `unset_path`, `ensure_parent`, `ensure_array`                            |
| Misc    | `new_id`, `parse_doc`, `obj`                                                                         |

## Data flow

- **Read**: `open` parses the whole file once; `find*` filters the in-memory
  `Vec<Value>` per collection; no per-query I/O.
- **Write**: mutate in memory, then `save()` serializes all collections to
  `<db>.tmp` and renames it over `<db>`.

## CLI flow

`Cli::parse()` (clap) → `run()` opens `Db` once → dispatches the subcommand →
prints the result. JSON args go through `read_json`, which accepts `-` for
stdin.
