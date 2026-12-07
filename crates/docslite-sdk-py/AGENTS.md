# docslite-sdk-py

Python bindings (PyO3/maturin) for `docslite-core`; produces the `docslite`
Python package. See `README.md` in this directory and the workspace
[AGENTS.md](../../AGENTS.md).

## Commands

```bash
cargo build -p docslite-sdk-py                          # host check (links libpython)
cd crates/docslite-sdk-py && maturin build --release    # wheel in target/wheels/
maturin develop                                     # editable install into venv
```

## Conventions

- FFI boundary is JSON strings only — no pyo3-serde conversions; the Python
  wrapper owns dict marshalling.
- `extension-module` feature stays off for `cargo build/test --workspace` (test
  executables need libpython); maturin enables it via `[tool.maturin] features`.
- Keep the `_core` method set in parity with `docslite-core`'s `Db` API.

## Validation

`cargo build -p docslite-sdk-py`; `maturin build` + a smoke `import docslite`.
