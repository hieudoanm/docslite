---
title: 'Build a todo app in Go with docslite'
description:
  'A todo REST API in Go with a real .docslite file behind it: cgo bindings to
  docslite-core give you Mongo-ish queries and updates in-process.'
author: 'hieudoan'
date: '2026-12-07'
order: 4
tags: ['tutorial', 'go', 'docslite']
---

# Build a todo app in Go with docslite

Go gets first-class docslite too: `crates/docslite-sdk-go` is a small C ABI over
`docslite-core` plus a cgo package — in-process, no subprocess, backed by a real
`.docslite` file.

This tutorial builds a small REST API on top of it: `GET`/`POST`/`PATCH`/
`DELETE /todos` backed by docslite queries and updates — one `main.go`, zero
dependencies beyond the standard library.

## Scaffold

The Go module fetches a prebuilt staticlib for your platform — inside the repo
it copies the local cargo output, outside it downloads from the latest release:

```bash
cd crates/docslite-sdk-go/go && go generate ./...
```

Then `go.mod`:

```go
module todoapp

go 1.24

require github.com/hieudoanm/docslite/crates/docslite-sdk-go/go v0.0.0

replace github.com/hieudoanm/docslite/crates/docslite-sdk-go/go => ./crates/docslite-sdk-go/go
```

(adjust the `replace` path if your app lives outside the repo). One file makes
the app:

```text
todoapp/
├── go.mod
└── main.go      # the REST API
```

## The app

```go
// main.go
package main

import (
	"encoding/json"
	"log"
	"net/http"

	"docslite"
)

var db *docslite.Db

type todoIn struct {
	Title    string `json:"title"`
	Priority string `json:"priority"`
	Done     bool   `json:"done"`
}

func writeJSON(w http.ResponseWriter, status int, v any) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	json.NewEncoder(w).Encode(v)
}

func writeErr(w http.ResponseWriter, status int, msg string) {
	writeJSON(w, status, map[string]string{"error": msg})
}

func main() {
	var err error
	db, err = docslite.Open("todos.docslite")
	if err != nil {
		log.Fatal(err)
	}
	defer db.Close()

	mux := http.NewServeMux()

	mux.HandleFunc("GET /todos", func(w http.ResponseWriter, r *http.Request) {
		filter := map[string]any{}
		if d := r.URL.Query().Get("done"); d != "" {
			filter["done"] = d == "true"
		}
		docs, err := db.FindWithOpts("todos", filter, &docslite.FindOpts{
			Sort:  map[string]int{"priority": -1},
			Limit: 100,
		})
		if err != nil {
			writeErr(w, 500, err.Error())
			return
		}
		writeJSON(w, 200, docs)
	})

	mux.HandleFunc("POST /todos", func(w http.ResponseWriter, r *http.Request) {
		var in todoIn
		if err := json.NewDecoder(r.Body).Decode(&in); err != nil || in.Title == "" {
			writeErr(w, 400, "title is required")
			return
		}
		if in.Priority == "" {
			in.Priority = "med"
		}
		id, err := db.Insert("todos", in)
		if err != nil {
			writeErr(w, 500, err.Error())
			return
		}
		writeJSON(w, 201, map[string]string{"_id": id})
	})

	mux.HandleFunc("GET /todos/{id}", func(w http.ResponseWriter, r *http.Request) {
		todo, ok, err := db.FindOne("todos", map[string]any{"_id": r.PathValue("id")})
		if err != nil {
			writeErr(w, 500, err.Error())
			return
		}
		if !ok {
			writeErr(w, 404, "not found")
			return
		}
		writeJSON(w, 200, todo)
	})

	mux.HandleFunc("PATCH /todos/{id}/done", func(w http.ResponseWriter, r *http.Request) {
		id := r.PathValue("id")
		if _, ok, _ := db.FindOne("todos", map[string]any{"_id": id}); !ok {
			writeErr(w, 404, "not found")
			return
		}
		if _, err := db.UpdateOne("todos", map[string]any{"_id": id},
			map[string]any{"$set": map[string]any{"done": true}}); err != nil {
			writeErr(w, 500, err.Error())
			return
		}
		todo, _, _ := db.FindOne("todos", map[string]any{"_id": id})
		writeJSON(w, 200, todo)
	})

	mux.HandleFunc("DELETE /todos/{id}", func(w http.ResponseWriter, r *http.Request) {
		if _, err := db.Remove("todos", map[string]any{"_id": r.PathValue("id")}); err != nil {
			writeErr(w, 500, err.Error())
			return
		}
		w.WriteHeader(204)
	})

	log.Println("listening on http://localhost:3000")
	log.Fatal(http.ListenAndServe(":3000", mux))
}
```

Run it:

```bash
go run .
```

```bash
curl localhost:3000/todos
curl -X POST localhost:3000/todos -H 'content-type: application/json' \
  -d '{"title": "write docs", "priority": "high"}'
curl -X PATCH localhost:3000/todos/<id>/done
curl 'localhost:3000/todos?done=false'
```

`docslite.Open("todos.docslite")` is **file-backed** — the data survives between
runs as a real `.docslite` database, and `docslite studio todos.docslite` opens
the same file in a browser UI. Documents cross the cgo boundary as JSON, so
filters and update documents are plain `map[string]any` — `{"done": false}` is a
real Mongo-style filter and `{"$set": ...}` a real update document.

## Where this goes next

- **Queries**: the full operator set — `$gte`, `$in`, `$regex`, `$elemMatch`,
  `$expr` — is in the [querying docs](/docs/guide/querying/).
- **Updates**: `$set`, `$inc`, `$push`, `$pull`, `$addToSet`, `$rename` — see
  [updating docs](/docs/guide/updating/).
- **The other bindings**:
  [Python](/blog/build-a-todo-app-in-python-with-docslite/) (PyO3/maturin),
  [Node.js](/blog/build-a-todo-app-in-node-with-docslite/) and
  [React](/blog/build-a-todo-app-in-react-with-docslite/) (`@docslite/sdk`).

The Go API mirrors the Rust `Db` surface — `Insert`, `Find`, `FindWithOpts`,
`Update`, `Upsert`, `Remove`, `Export`/`Import` — so anything the CLI can do,
`docslite.Open` can do, in-process. The runnable version of this app lives in
[`examples/go`](https://github.com/hieudoanm/docslite/tree/master/examples/go).
