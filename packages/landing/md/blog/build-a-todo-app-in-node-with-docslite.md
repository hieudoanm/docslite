---
title: 'Build a todo app in Node.js with docslite'
description:
  'A todo REST API in Node with zero database server: the docslite WASM build
  gives you Mongo-ish queries and updates, persisted to a JSON file.'
author: 'hieudoan'
date: '2026-12-07'
order: 2
tags: ['tutorial', 'node', 'wasm', 'docslite']
---

# Build a todo app in Node.js with docslite

The browser isn't the only place `@docslite/sdk` runs — the same wasm-bindgen
build works in Node, and since Node has a real filesystem you can persist the
database to an actual file instead of `localStorage`.

This tutorial builds a small REST API on top of it: `GET`/`POST`/`PATCH`/
`DELETE /todos` backed by docslite queries and updates — one database wrapper,
one Express app, ~120 lines total.

## Scaffold

Create `package.json`:

```json
{
  "name": "todoapp",
  "private": true,
  "type": "module",
  "dependencies": {
    "@docslite/sdk": "https://github.com/hieudoanm/docslite/releases/latest/download/docslite-sdk-wasm-latest.tar.gz",
    "express": "^5.0.0"
  }
}
```

then install:

```bash
npm install
# or: pnpm add https://github.com/hieudoanm/docslite/releases/latest/download/docslite-sdk-wasm-latest.tar.gz express
```

`@docslite/sdk` is not on the npm registry yet — install the release tarball by
URL. Two files make the app:

```text
todoapp/
├── package.json
└── src/
    ├── db.mjs      # the docslite wrapper + persistence
    └── server.mjs  # the REST API
```

## The database wrapper

Every wasm export takes a JSON string and returns a JSON string — failures come
back as `{"error": "..."}`. In Node there is no `fetch` for local files, so boot
the wasm with `initSync` and the bytes of `docslite_wasm_bg.wasm` (resolved
relative to the package's own entry point, so it works regardless of install
location):

```js
// src/db.mjs
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import {
  initSync,
  open,
  insert,
  find_opts,
  find_one,
  update,
  remove,
  export_db,
  import_db,
} from '@docslite/sdk';

const parse = (v) => {
  const j = JSON.parse(String(v));
  if (j && typeof j === 'object' && 'error' in j) throw new Error(j.error);
  return j;
};

const jsUrl = new URL(import.meta.resolve('@docslite/sdk'));
initSync({ module: readFileSync(new URL('./docslite_wasm_bg.wasm', jsUrl)) });

const DB_FILE = 'todos.json';

export const ready = () => {
  open(''); // empty seed = empty db
  if (existsSync(DB_FILE)) {
    try {
      parse(import_db(readFileSync(DB_FILE, 'utf8')));
    } catch {
      // Corrupt save — start fresh instead of crashing.
    }
  }
};

const save = () => writeFileSync(DB_FILE, String(export_db()));

export const addTodo = (title, priority = 'med') => {
  const id = parse(
    insert('todos', JSON.stringify({ title, done: false, priority }))
  );
  save();
  return id;
};

export const todos = (filter = {}, limit = 100) =>
  parse(
    find_opts(
      'todos',
      JSON.stringify(filter),
      JSON.stringify({ sort: [['priority', false]], skip: 0, limit })
    )
  );

export const getTodo = (id) =>
  parse(find_one('todos', JSON.stringify({ _id: id })));

export const doneTodo = (id) => {
  parse(
    update(
      'todos',
      JSON.stringify({ _id: id }),
      JSON.stringify({ $set: { done: true } })
    )
  );
  save();
};

export const removeTodo = (id) => {
  parse(remove('todos', JSON.stringify({ _id: id })));
  save();
};
```

The database is **in-memory** — `export_db()` snapshots it to JSON and
`import_db()` merges it back by `_id`. `ready()` restores `todos.json` on boot
and every mutation calls `save()`. That same `export_db()` output doubles as a
`.docslite` file — the CLI auto-upgrades JSON content to binary on the next
write.

## The REST API

```js
// src/server.mjs
import express from 'express';
import { ready, addTodo, todos, getTodo, doneTodo, removeTodo } from './db.mjs';

ready();

const app = express();
app.use(express.json());

app.get('/todos', (req, res) => {
  const filter =
    req.query.done === undefined ? {} : { done: req.query.done === 'true' };
  res.json(todos(filter));
});

app.post('/todos', (req, res) => {
  const { title, priority = 'med' } = req.body ?? {};
  if (!title) return res.status(400).json({ error: 'title is required' });
  res.status(201).json({ _id: addTodo(title, priority) });
});

app.get('/todos/:id', (req, res) => {
  const todo = getTodo(req.params.id);
  todo ? res.json(todo) : res.status(404).json({ error: 'not found' });
});

app.patch('/todos/:id/done', (req, res) => {
  if (!getTodo(req.params.id))
    return res.status(404).json({ error: 'not found' });
  doneTodo(req.params.id);
  res.json(getTodo(req.params.id));
});

app.delete('/todos/:id', (req, res) => {
  removeTodo(req.params.id);
  res.status(204).end();
});

app.listen(3000, () => console.log('listening on http://localhost:3000'));
```

Run it:

```bash
node src/server.mjs
```

```bash
curl localhost:3000/todos
curl -X POST localhost:3000/todos -H 'content-type: application/json' \
  -d '{"title": "write docs", "priority": "high"}'
curl -X PATCH localhost:3000/todos/<id>/done
curl 'localhost:3000/todos?done=false'
```

That is the whole API: Express routing, and docslite doing the storage and
querying. `todos({ done: false })` is a real Mongo-style filter — the
`?done=false` query param maps straight onto it; add `{"priority":"high"}` or a
dotted path like `{"meta.sprint":3}` and it just works.

## Where this goes next

- **The CLI instead of a server**: if you want file-backed `.docslite` databases
  without the wasm detour, the [docslite CLI](/docs/guide/commands/) does
  `insert`/`find`/`update`/`remove` directly — `docslite studio` gives you a
  browser UI over the same file.
- **Queries**: the full operator set — `$gte`, `$in`, `$regex`, `$elemMatch`,
  `$expr` — is in the [querying docs](/docs/guide/querying/).
- **Updates**: `$set`, `$inc`, `$push`, `$pull`, `$addToSet`, `$rename` — see
  [updating docs](/docs/guide/updating/).

The wasm API surface is exactly what the CLI uses, so anything you can do in the
terminal you can do here — the only difference is the in-memory `Db`, which is
why `export_db`/`import_db` is your persistence layer.
