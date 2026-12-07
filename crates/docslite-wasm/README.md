# docslite-wasm (`@docslite/wasm`)

wasm-bindgen bindings of `docslite-core` for the browser and Node.js
(`wasm32-unknown-unknown`). See [`AGENTS.md`](AGENTS.md).

The wasm target has no filesystem, so the SDK wraps a single in-memory `Db`
(`Db::memory()`):

- `open(seed_json)` — create/reset the database, optionally seeded from a
  docslite JSON export (`export_db` output, `{"<collection>": [doc, ...]}`).
- All query/write exports run against that one database (thread-local).
- `export_db()` returns the whole database as JSON — persist it wherever you
  like (localStorage, IndexedDB, a file downloaded from the page).

File-backed `.docslite` databases cannot be opened in the browser — ship the
JSON export instead (`docslite --db words.docslite export`).

## Build

```bash
make build-wasm   # cargo build --release --target wasm32-unknown-unknown
                  # + wasm-bindgen --target web -> pkg/ (gitignored)
pnpm --filter @docslite/wasm run build:wasm
```

Requires the `wasm32-unknown-unknown` target and `wasm-bindgen-cli` (installed
by the Makefile).

## Usage

```ts
import init, {
  open,
  insert,
  find,
  find_one,
  find_opts,
  insert_many,
  update,
  update_many,
  remove,
  count,
  distinct,
  drop_collection,
  replace_one,
  upsert,
  collections,
  export_db,
  import_db,
} from "@docslite/wasm";

await init(); // or initSync() in Node

open(""); // empty seed = empty db
insert("users", JSON.stringify({ name: "ann", age: 30 }));
find("users", JSON.stringify({ age: { $gte: 18 } })); // -> JSON string
JSON.parse(find_one("users", JSON.stringify({ name: "ann" })));
```

Every export takes and returns `JsValue` strings holding serialized JSON —
`JSON.parse` the results. Failures come back as `{"error": "..."}` instead of
throwing.

Query/update operators match the CLI/core DSL:
`$eq $ne $gt $gte $lt $lte $in $nin $exists $regex $options $type $size $all $elemMatch $expr`,
`$and/$or/$nor`, dotted paths, sort/skip/limit/projection; updates support
`$set $unset $inc $push $pull $addToSet $mul $rename $setOnInsert`. See
`docs/usage.md` for the full reference.
