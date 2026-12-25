# docslite-sdk-wasm (`@docslite/sdk`)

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
pnpm --filter @docslite/sdk run build:wasm
```

Requires the `wasm32-unknown-unknown` target and `wasm-bindgen-cli` (installed
by the Makefile).

## Without the npm registry

Releases attach two artifacts:

- **`docslite-sdk-wasm-latest.tar.gz`** — install straight from the release URL:

  ```bash
  pnpm add https://github.com/hieudoanm/docslite/releases/latest/download/docslite-sdk-wasm-latest.tar.gz
  # or: npm install <same-url>
  ```

- **`docslite-sdk-wasm-latest.zip`** — the whole `pkg/` bundle
  (`docslite_wasm.js`, `docslite_wasm_bg.wasm`, `docslite_wasm.d.ts`) for use
  without a package manager. Unzip it and either:

- **serve it statically** — the glue fetches the `.wasm` relative to itself, so
  `init()` with no arguments just works:

  ```html
  <script type="module">
    import init, {
      open,
      insert,
      find,
    } from "/docslite-sdk-wasm/docslite_wasm.js";
    await init();
    open("");
    insert("users", JSON.stringify({ name: "ada" }));
    console.log(JSON.parse(find("users", "{}")));
  </script>
  ```

- **or pass the URL explicitly**:
  `init('https://example.com/docslite_wasm_bg.wasm')`.

Any static host works — GitHub Pages, unpkg-style CDNs, your own server. In Node
there is no `fetch` for local files — read the bytes yourself and use
`initSync`:

```js
import { readFileSync } from "node:fs";
import initSync, * as docslite from "./docslite_wasm.js";

initSync(readFileSync("./docslite_wasm_bg.wasm"));
```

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
  json_to_xml,
  xml_to_json,
  generate_json_schema,
  validate_json_schema,
} from "@docslite/sdk";

await init(); // or initSync() in Node

open(""); // empty seed = empty db
insert("users", JSON.stringify({ name: "ann", age: 30 }));
find("users", JSON.stringify({ age: { $gte: 18 } })); // -> JSON string
JSON.parse(find_one("users", JSON.stringify({ name: "ann" })));

// Standalone data utilities:
const xml = JSON.parse(
  json_to_xml(JSON.stringify({ user: { name: "ann" } }), "user")
);
const json = JSON.parse(xml_to_json(xml, true));
const schema = JSON.parse(
  generate_json_schema(JSON.stringify({ name: "ann", age: 30 }))
);
const report = JSON.parse(
  validate_json_schema(
    JSON.stringify(schema),
    JSON.stringify({ name: "ann", age: 30 })
  )
);
```

Every export takes and returns `JsValue` strings holding serialized JSON —
`JSON.parse` the results. `json_to_xml` therefore returns a JSON string whose
parsed value is the XML text. Failures come back as `{"error": "..."}` instead
of throwing.

Query/update operators match the CLI/core DSL:
`$eq $ne $gt $gte $lt $lte $in $nin $exists $regex $options $type $size $all $elemMatch $expr`,
`$and/$or/$nor`, dotted paths, sort/skip/limit/projection; updates support
`$set $unset $inc $push $pull $addToSet $mul $rename $setOnInsert`. See
`docs/usage.md` for the full reference.
