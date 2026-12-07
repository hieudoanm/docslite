import init, {
  open,
  insert,
  find,
  find_opts,
  update,
  remove,
  export_db,
  import_db,
} from '@docslite/sdk';

export interface Todo {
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

export const addTodo = async (todo: Omit<Todo, '_id'>) =>
  parse<string>(insert('todos', JSON.stringify(todo)));

export const todos = async (filter: object = {}, limit = 100) =>
  parse<Todo[]>(
    find_opts(
      'todos',
      JSON.stringify(filter),
      JSON.stringify({ sort: [['priority', false]], skip: 0, limit })
    )
  );

export const toggleTodo = async (id: string, done: boolean) =>
  parse<boolean>(
    update(
      'todos',
      JSON.stringify({ _id: id }),
      JSON.stringify({ $set: { done } })
    )
  );

export const deleteTodo = async (id: string) =>
  parse<number>(remove('todos', JSON.stringify({ _id: id })));

// Persist the whole DB wherever you like — here, localStorage.
export const save = () => localStorage.setItem('todos.db', String(export_db()));
export const load = () => {
  const raw = localStorage.getItem('todos.db');
  if (!raw) return;
  try {
    parse<number>(import_db(raw));
  } catch {
    // Corrupt or stale save — start fresh instead of crashing.
    localStorage.removeItem('todos.db');
  }
};
