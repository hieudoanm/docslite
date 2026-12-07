# examples

Runnable versions of the blog tutorials — a todo REST API (React uses
localStorage instead of a server). Each example uses the in-repo SDK, so they
work on a fresh clone without a release.

| Dir       | Stack                              | SDK source                                |
| --------- | ---------------------------------- | ----------------------------------------- |
| `react/`  | React + Vite + `@docslite/sdk`     | `crates/docslite-sdk-wasm` (`link:`)      |
| `node/`   | Node + Express + `@docslite/sdk`   | `crates/docslite-sdk-wasm` (`link:`)      |
| `python/` | Python + FastAPI + `docslite`      | `crates/docslite-sdk-py` (uv path source) |
| `go/`     | Go + `net/http` + `docslite` (cgo) | `crates/docslite-sdk-go/go` (`replace`)   |

## Prerequisites

- `react`/`node`: `make -C crates/docslite-sdk-wasm build-wasm` once (needs the
  `wasm32` target + `wasm-bindgen-cli`).
- `go`: `go generate ./...` inside `crates/docslite-sdk-go/go` once — copies the
  local `cargo build --release -p docslite-sdk-go` output, or downloads the
  prebuilt staticlib from the latest release.
- `python`: a Rust toolchain — `uv sync` builds the extension with maturin.

## Run

```bash
cd examples/react  && pnpm install && pnpm dev      # http://localhost:5173
cd examples/node   && pnpm install && node src/server.mjs   # :3000
cd examples/python && uv sync && uv run uvicorn app:app --port 3000
cd examples/go     && go run .                      # :3000 (after prereq)
```

Node/Python/Go persist to `todos.json` / `todos.docslite` in the example dir
(gitignored); React persists to `localStorage`.
