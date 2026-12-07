---
title: 'Build a React app with docslite'
description:
  'A task-list app in the browser with zero backend: docslite compiled to WASM
  gives you Mongo-ish queries and updates entirely client-side.'
author: 'hieudoan'
date: '2026-12-07'
order: 1
tags: ['tutorial', 'react', 'wasm', 'docslite']
---

# Build a React app with docslite

Most "save it locally" tutorials reach for `localStorage` and call it a day.
That works until you want real queries — "all open tasks due this week, sorted
by priority" is a filter language, not a `JSON.parse` away.

[docslite](https://github.com/hieudoanm/docslite) ships a WASM build
(`@docslite/wasm`) that runs the same engine as the CLI inside the browser. This
tutorial builds a small task manager on it: insert, query, update, delete — no
server, no database file, ~80 lines of app code.

## Scaffold

In your project (or a fresh folder with your usual bundler), add a
`package.json`:

```json
{
  "name": "taskapp",
  "private": true,
  "type": "module",
  "dependencies": {
    "@docslite/wasm": "0.0.1",
    "react": "^19.0.0",
    "react-dom": "^19.0.0"
  },
  "devDependencies": {
    "typescript": "^5.0.0"
  }
}
```

then install:

```bash
npm install
```

`@docslite/wasm` is a pnpm workspace package — until it is published to npm,
install it from the repo instead:

```bash
npm install github:hieudoanm/docslite#crates/docslite-wasm
```

and build `pkg/` first (`make -C crates/docslite-wasm build-wasm`), or point
your bundler at the source directory. The generated `pkg/` is what the package's
`main`/`exports` resolve to.

The app is four files:

```text
taskapp/
├── package.json
├── index.html
└── src/
    ├── main.tsx      # mounts <App/> into #root
    ├── App.tsx       # the UI
    └── db.ts         # the docslite wrapper
```

```html
<!-- index.html -->
<!doctype html>
<html>
  <body>
    <div id="root"></div>
    <script type="module" src="/src/main.tsx"></script>
  </body>
</html>
```

```tsx
// src/main.tsx
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import App from './App';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App />
  </StrictMode>
);
```

## The database wrapper

Every wasm export takes a JSON string and returns a JSON string — failures come
back as `{"error": "..."}`. Wrap that once in `src/db.ts`:

```ts
// src/db.ts
import init, {
  open,
  insert,
  find,
  find_opts,
  update,
  remove,
  export_db,
  import_db,
} from '@docslite/wasm';

export interface Task {
  _id?: string;
  title: string;
  done: boolean;
  priority: 'low' | 'med' | 'high';
}

const parse = <T>(v: unknown): T => {
  const j = JSON.parse(String(v));
  if (j && typeof j === 'object' && 'error' in j) throw new Error(j.error);
  return j as T;
};

// init() loads the .wasm once; open() resets the in-memory Db.
export const ready = init().then(() => open(''));

export const addTask = async (task: Omit<Task, '_id'>) =>
  parse<string>(insert('tasks', JSON.stringify(task)));

export const tasks = async (filter: object = {}, limit = 100) =>
  parse<Task[]>(
    find_opts(
      'tasks',
      JSON.stringify(filter),
      JSON.stringify({ sort: [['priority', false]], skip: 0, limit })
    )
  );

export const toggleTask = async (id: string, done: boolean) =>
  parse<boolean>(
    update(
      'tasks',
      JSON.stringify({ _id: id }),
      JSON.stringify({ $set: { done } })
    )
  );

export const deleteTask = async (id: string) =>
  parse<number>(remove('tasks', JSON.stringify({ _id: id })));

// Persist the whole DB wherever you like — here, localStorage.
export const save = () => localStorage.setItem('tasks.db', String(export_db()));
export const load = () => {
  const raw = localStorage.getItem('tasks.db');
  if (raw) parse<number>(import_db(raw));
};
```

Two details worth noticing:

- `find_opts` takes the same `FindOpts` shape as the Rust API —
  `{"sort":[["priority",false]],"skip":0,"limit":100}`. `false` sorts
  descending.
- The database is **in-memory**. `export_db()` snapshots it to JSON and
  `import_db()` merges it back by `_id` — that pair is your persistence layer.
  Call `save()` after mutations (or debounce it).

## The app

```tsx
// src/App.tsx
import { useEffect, useState, type FormEvent } from 'react';
import {
  ready,
  addTask,
  tasks,
  toggleTask,
  deleteTask,
  save,
  load,
  type Task,
} from './db';

const App = () => {
  const [items, setItems] = useState<Task[]>([]);
  const [title, setTitle] = useState('');

  const refresh = () => tasks({ done: false }).then(setItems);

  useEffect(() => {
    ready.then(() => {
      load();
      refresh();
    });
  }, []);

  const submit = async (e: FormEvent) => {
    e.preventDefault();
    if (!title.trim()) return;
    await addTask({ title: title.trim(), done: false, priority: 'med' });
    setTitle('');
    save();
    refresh();
  };

  const toggle = async (t: Task) => {
    await toggleTask(t._id!, !t.done);
    save();
    refresh();
  };

  const remove = async (t: Task) => {
    await deleteTask(t._id!);
    save();
    refresh();
  };

  return (
    <main>
      <h1>Tasks</h1>
      <form onSubmit={submit}>
        <input
          value={title}
          onChange={(e) => setTitle(e.target.value)}
          placeholder="What needs doing?"
        />
        <button>Add</button>
      </form>
      <ul>
        {items.map((t) => (
          <li key={t._id}>
            <label>
              <input
                type="checkbox"
                checked={t.done}
                onChange={() => toggle(t)}
              />
              {t.title} <em>({t.priority})</em>
            </label>{' '}
            <button onClick={() => remove(t)}>delete</button>
          </li>
        ))}
      </ul>
    </main>
  );
};

export default App;
```

Run it with whatever your project already uses (`npm run dev`, `vite`,
`webpack serve`, …) — the only requirement is that the bundler can load the
`.wasm` file `@docslite/wasm` ships.

That is the whole app: a form, a list, and docslite doing the storage and
querying. `tasks({ done: false })` is a real Mongo-style filter; add
`{"priority":"high"}` or a dotted path like `{"meta.sprint":3}` and it just
works.

## Where this goes next

- **Queries**: the full operator set — `$gte`, `$in`, `$regex`, `$elemMatch`,
  `$expr` — is in the [querying docs](/docs/guide/querying/).
- **Updates**: `$set`, `$inc`, `$push`, `$pull`, `$addToSet`, `$rename` — see
  [updating docs](/docs/guide/updating/).
- **Bigger data**: the wasm build is for small/medium working sets. For a real
  `.docslite` file, use the [CLI](/docs/guide/commands/) or `docslite studio` —
  and `export` the JSON when you need it in the browser.

The complete runnable version of this app lives in the
[docslite repo](https://github.com/hieudoanm/docslite) discussions — the wasm
API surface is exactly what the CLI uses, so anything you can do in the terminal
you can do here.
