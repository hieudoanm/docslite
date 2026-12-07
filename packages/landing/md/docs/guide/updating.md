---
title: Updating
order: 4
---

# Updating

`update`/`update-many`/`upsert` take an update document whose keys are all
`$`-operators. Dotted paths create missing parent objects (and arrays for
numeric segments).

```bash
docslite --db app.docslite update-many users '{"city":"SG"}' \
  '{"$set":{"vip":true},"$inc":{"loginCount":1}}'
```

| Operator       | Effect                                                                  |
| -------------- | ----------------------------------------------------------------------- |
| `$set`         | set fields (dotted paths create missing parents)                        |
| `$setOnInsert` | like `$set`, but only on upsert-inserted docs                           |
| `$unset`       | remove fields                                                           |
| `$inc`         | add a number to a field (missing = 0)                                   |
| `$mul`         | multiply a numeric field                                                |
| `$push`        | append a value to an array field                                        |
| `$addToSet`    | append only if the value isn't already present                          |
| `$pull`        | remove array elements equal to a value or matching a `{"$gt": n}` query |
| `$rename`      | rename a field (errors if the target exists)                            |

```bash
docslite --db app.docslite update users '{"name":"ada"}' \
  '{"$push":{"tags":"vip"},"$pull":{"tags":"trial"}}'
```

## update vs update-many vs upsert vs replace-one

- `update` — first match only, prints `1`/`0`.
- `update-many` — every match, prints the count.
- `upsert` — update the first match; if nothing matches, insert a document built
  from equality fields in the filter plus `$set`/`$setOnInsert`. Prints the new
  `_id`, or `updated`.
- `replace-one` — swap the whole document (no operators allowed), prints
  `1`/`0`.

```bash
docslite --db app.docslite upsert users '{"email":"a@b.c"}' \
  '{"$setOnInsert":{"role":"member"},"$set":{"lastSeen":"today"}}'
```

## remove

`remove` deletes every match (empty filter deletes the whole collection) and
prints the count. `drop <collection>` removes the collection itself.
