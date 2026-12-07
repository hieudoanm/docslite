# docslite example — Python

Todo REST API on the `docslite` PyO3 package (FastAPI). File-backed
`todos.docslite`.

```bash
uv sync                                    # builds docslite-sdk-py via maturin
uv run uvicorn app:app --port 3000         # :3000
```

See `../README.md` for the other examples.
