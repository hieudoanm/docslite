---
title: WASM SDK
order: 11
---

# WASM SDK

`@docslite/sdk` exposes the whole engine to JavaScript — the same query and
update DSL as the CLI — compiled to `wasm32-unknown-unknown` via wasm-bindgen.

## Model

The wasm target has no filesystem, so the SDK wraps **one in-memory `Db`**
(`Db::memory()`), held in a thread-local:

```ts
import init, { open, insert, find, export_db } from '@docslite/sdk';

await init(); // browser; initSync() works in Node

open(''); // "" = empty db, or a docslite JSON export to seed
insert('users', JSON.stringify({ name: 'ada', age: 30 }));
JSON.parse(find('users', JSON.stringify({ age: { $gte: 18 } })));
```

- `open(seed_json)` creates/resets the database; pass `export_db()` output
  (`{"<collection>": [doc, ...]}`) to seed it.
- Every export takes and returns `JsValue` strings holding serialized JSON —
  `JSON.parse` the results. Failures come back as `{"error": "..."}` instead of
  throwing.
- `export_db()` returns the whole database as JSON — persist it in localStorage,
  IndexedDB, or a downloaded file.

All 17 operations are exported: `insert`, `insert_many`, `find`, `find_opts`,
`find_one`, `count`, `distinct`, `update`, `update_many`, `upsert`,
`replace_one`, `remove`, `collections`, `drop_collection`, `export_db`,
`import_db`.

## Building

```bash
cd crates/docslite-sdk-wasm
make build-wasm   # cargo build --release --target wasm32-unknown-unknown
                  # + wasm-bindgen --target web -> pkg/ (gitignored)
```

`pkg/` is generated, not committed — consumers run `build:wasm` (or the
Makefile) first. The package is a pnpm workspace member
(`pnpm --filter @docslite/sdk run build:wasm`).

Releases attach two artifacts for use without the npm registry:

- **`docslite-sdk-wasm-latest.tar.gz`** — a packable tarball, installable by
  URL:

  ```bash
  pnpm add https://github.com/hieudoanm/docslite/releases/latest/download/docslite-sdk-wasm-latest.tar.gz
  ```

- **`docslite-sdk-wasm-latest.zip`** — the whole `pkg/` bundle for use without a
  package manager. Unzip it, serve the folder statically, and import the glue
  directly:

```html
<script type="module">
  import init, { open, find } from '/docslite-sdk-wasm/docslite_wasm.js';
  await init(); // fetches docslite_wasm_bg.wasm next to the module
  open('');
  console.log(JSON.parse(find('users', '{}')));
</script>
```

`init()` accepts an explicit URL too (`init('https://…/docslite_wasm_bg.wasm')`)
if the files live on different hosts. In Node, read the bytes and use `initSync`
instead — there is no `fetch` for local files.

## Limits

!!! warning File-backed `.docslite` databases cannot be opened in the browser —
ship the JSON export instead: `docslite --db words.docslite export words.json`,
then `open()` with its contents. Large databases are heavy to ship to a page;
the wasm SDK is best for small/medium working sets.
