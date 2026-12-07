# 12 — Operations

## Known limits (`shortcut:` debt in `lib.rs`)

| Limit                                | Consequence                                | Upgrade when                                              |
| ------------------------------------ | ------------------------------------------ | --------------------------------------------------------- |
| Whole-file JSON rewrite per mutation | O(db size) per write                       | writes get slow / file grows large → sled/redb page store |
| Full collection scan per query       | O(n) per find                              | a query profile shows scans hurting → in-memory indexes   |
| No transactions                      | multi-doc updates aren't atomic as a group | callers need atomic batches → single-save batch API       |
| Single writer                        | concurrent processes clobber each other    | multi-process access needed → file lock or server mode    |
| `$push` into missing dotted parents  | creates literal dotted key edge cases      | real usage hits it → proper parent creation               |

## Failure modes

- **Crash mid-write**: safe — `.tmp` + rename means the old file survives.
- **Corrupt db file**: `Db::open` fails with `InvalidData`; restore from
  VCS/backup (the file is meant to be committed).
- **Disk full on save**: `fs::write` errors, db file untouched.

## Debugging

- `docslite find <coll> '{}'` dumps a whole collection.
- The db file is plain JSON — `jq`, editors, `git diff` all work.
- `RUST_BACKTRACE=1` for panics (e.g. `$push` onto a non-array).
