---
title: 'Build a todo app in Python with docslite'
description:
  'A todo REST API in Python with a real .docslite file behind it: the docslite
  package gives you Mongo-ish queries and updates in-process.'
author: 'hieudoan'
date: '2026-12-07'
order: 3
tags: ['tutorial', 'python', 'docslite']
---

# Build a todo app in Python with docslite

Python finally gets first-class docslite: the `docslite` package is a
PyO3/maturin binding that wraps the same Rust core as the CLI — in-process, no
subprocess, and backed by a real `.docslite` file.

This tutorial builds a small REST API on top of it: `GET`/`POST`/`PATCH`/
`DELETE /todos` backed by docslite queries and updates — one dependency block,
one FastAPI app, ~90 lines total.

## Scaffold

Create `pyproject.toml`:

```toml
[project]
name = "todoapp"
version = "0.1.0"
requires-python = ">=3.11"
dependencies = [
    "docslite @ https://github.com/hieudoanm/docslite/releases/latest/download/docslite-sdk-py-latest.tar.gz",
    "fastapi>=0.115",
    "uvicorn>=0.30",
]
```

The docslite package is not on PyPI yet — the direct URL installs the release
sdist. pip builds the Rust extension from source, so you need a Rust toolchain
(`rustup`) and Python 3.11+:

```bash
uv sync        # or: pip install .
```

One file makes the app:

```text
todoapp/
├── pyproject.toml
└── app.py       # the REST API
```

## The app

```python
# app.py
from fastapi import FastAPI, HTTPException
from pydantic import BaseModel

import docslite

db = docslite.connect("todos.docslite")
app = FastAPI()


class TodoIn(BaseModel):
    title: str
    priority: str = "med"
    done: bool = False


@app.get("/todos")
def listing(done: bool | None = None):
    filt = {} if done is None else {"done": done}
    return db.find("todos", filt, sort={"priority": -1})


@app.post("/todos", status_code=201)
def create(todo: TodoIn):
    return {"_id": db.insert("todos", todo.model_dump())}


@app.get("/todos/{todo_id}")
def get_one(todo_id: str):
    todo = db.find_one("todos", {"_id": todo_id})
    if not todo:
        raise HTTPException(404, "not found")
    return todo


@app.patch("/todos/{todo_id}/done")
def mark_done(todo_id: str):
    if not db.find_one("todos", {"_id": todo_id}):
        raise HTTPException(404, "not found")
    db.update("todos", {"_id": todo_id}, {"$set": {"done": True}})
    return db.find_one("todos", {"_id": todo_id})


@app.delete("/todos/{todo_id}", status_code=204)
def remove(todo_id: str):
    db.remove("todos", {"_id": todo_id})


if __name__ == "__main__":
    import uvicorn

    uvicorn.run(app, port=3000)
```

Run it:

```bash
uv run uvicorn app:app --port 3000
```

```bash
curl localhost:3000/todos
curl -X POST localhost:3000/todos -H 'content-type: application/json' \
  -d '{"title": "write docs", "priority": "high"}'
curl -X PATCH localhost:3000/todos/<id>/done
curl 'localhost:3000/todos?done=false'
```

Unlike the WASM build, `docslite.connect("todos.docslite")` is **file-backed** —
the data survives between runs as a real `.docslite` database (binary redb under
the hood), and `docslite studio todos.docslite` opens the same file in a browser
UI.

That is the whole API: FastAPI routing, and docslite doing the storage and
querying. `db.find("todos", {"done": False})` is a real Mongo-style filter — the
`?done=false` query param maps straight onto it; add `{"priority": "high"}` or a
dotted path like `{"meta.sprint": 3}` and it just works. `sort` takes a
`{field: 1|-1}` dict — `{"priority": -1}` orders descending.

## Where this goes next

- **Queries**: the full operator set — `$gte`, `$in`, `$regex`, `$elemMatch`,
  `$expr` — is in the [querying docs](/docs/guide/querying/).
- **Updates**: `$set`, `$inc`, `$push`, `$pull`, `$addToSet`, `$rename` — see
  [updating docs](/docs/guide/updating/).
- **Bulk reads**: `db.export()` dumps the whole database as a dict;
  `docslite export --jsonl` on the CLI gives the one-doc-per-line shape for
  pandas/polars.
- **In the browser instead**: the
  [React](/blog/build-a-todo-app-in-react-with-docslite/) and
  [Node.js](/blog/build-a-todo-app-in-node-with-docslite/) versions run the same
  engine client-side via `@docslite/sdk`.

The Python API mirrors the Rust `Db` surface one-to-one, so anything the CLI can
do, `docslite.connect` can do — in-process.
