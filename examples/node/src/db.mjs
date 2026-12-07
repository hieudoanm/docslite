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
