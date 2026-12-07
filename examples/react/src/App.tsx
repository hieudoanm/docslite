import { useEffect, useState, type FormEvent } from 'react';
import {
  ready,
  addTodo,
  todos,
  toggleTodo,
  deleteTodo,
  save,
  load,
  type Todo,
} from './db';

const App = () => {
  const [items, setItems] = useState<Todo[]>([]);
  const [title, setTitle] = useState('');

  const refresh = () => todos({ done: false }).then(setItems);

  useEffect(() => {
    ready.then(() => {
      load();
      refresh();
    });
  }, []);

  const submit = async (e: FormEvent) => {
    e.preventDefault();
    if (!title.trim()) return;
    await addTodo({ title: title.trim(), done: false, priority: 'med' });
    setTitle('');
    save();
    refresh();
  };

  const toggle = async (t: Todo) => {
    await toggleTodo(t._id!, !t.done);
    save();
    refresh();
  };

  const remove = async (t: Todo) => {
    await deleteTodo(t._id!);
    save();
    refresh();
  };

  return (
    <main>
      <h1>Todos</h1>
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
