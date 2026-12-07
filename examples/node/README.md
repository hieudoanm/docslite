# docslite example — Node.js

Todo REST API on `@docslite/sdk` (Express). In-memory DB persisted to
`todos.json` via `export_db`/`import_db`.

```bash
make -C ../../crates/docslite-sdk-wasm build-wasm   # once
pnpm install
node src/server.mjs                            # :3000
```

See `../README.md` for the other examples.
