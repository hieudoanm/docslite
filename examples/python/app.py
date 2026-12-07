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
