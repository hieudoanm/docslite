---
title: Querying
order: 3
---

# Querying

Filters are JSON objects passed to `find`, `find-one`, `update`, `update-many`,
`upsert`, `replace-one`, `remove` and `count`. Field equality is `$eq`
shorthand; dotted paths (`a.b.0.c`) index into nested objects and arrays.

```bash
docslite --db app.docslite find users '{"city":"SG","age":{"$gte":30}}'
docslite --db app.docslite find orders '{"items.0.sku":"a","total":{"$gt":100}}'
```

## Operators

| Operator                  | Matches                                                                                                |
| ------------------------- | ------------------------------------------------------------------------------------------------------ |
| `$eq`                     | field equals the value                                                                                 |
| `$ne`                     | field does not equal the value                                                                         |
| `$gt` `$gte` `$lt` `$lte` | numeric/string ordering                                                                                |
| `$in` `$nin`              | field is / is not in the given array                                                                   |
| `$exists`                 | field presence (`true`/`false`)                                                                        |
| `$regex`                  | string field matches the regex pattern                                                                 |
| `$size`                   | array field length equals the number                                                                   |
| `$all`                    | array field contains every given value                                                                 |
| `$elemMatch`              | array has an element matching a filter                                                                 |
| `$type`                   | BSON-ish type name (`string`, `number`, `int`, `double`, `bool`, `object`, `array`, `null`, `missing`) |

`$regex` accepts an optional `$options` string: `i` (case-insensitive), `m`
(multiline), `s` (dot matches newline), `x` (ignore whitespace).

```bash
docslite --db app.docslite find users \
  '{"name":{"$regex":"^a","$options":"i"}}'
```

## Logic

Top-level keys can be field paths or the logical operators `$and`, `$or`, `$nor`
(each takes an array of sub-filters).

```bash
docslite --db app.docslite find users \
  '{"$or":[{"age":{"$lt":30}},{"vip":true}]}'
```

`$expr` compares values inside the document itself — each operand is `"$path"`
or a literal, combined with `$eq`/`$ne`/`$gt`/`$gte`/`$lt`/`$lte` (plus `$and`,
`$or`, `$not`).

```bash
docslite --db app.docslite find orders '{"$expr":{"$gt":["$total","$discountedTotal"]}}'
```

## Missing fields

A missing field compares as absent: it matches `$ne`, `$nin`, `$exists: false`
and never matches `$eq`/`$gt`/etc.

## Sorting, paging, projection

`find`/`find-one` take flags (not part of the filter JSON):

```bash
docslite --db app.docslite find users '{}' \
  --sort '{"total":-1,"name":1}' --skip 20 --limit 10 \
  --projection '{"name":1,"city":1}'
```

- `--sort` — JSON object of field → `1` (asc) / `-1` (desc); multi-key allowed.
- `--skip` / `--limit` — offset and page size.
- `--projection` — `{"name":1}` includes only those fields (`_id` included
  unless `"_id":0`); `{"secret":0}` excludes instead.
