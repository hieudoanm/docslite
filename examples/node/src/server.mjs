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
