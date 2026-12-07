// Todo REST API backed by docslite (cgo bindings to docslite-core).
//
// Prerequisite: `go generate ./...` inside crates/docslite-sdk-go/go (fetches the
// staticlib). Run: `go run .` then `curl localhost:3000/todos`.
package main

import (
	"encoding/json"
	"log"
	"net/http"

	"github.com/hieudoanm/docslite/crates/docslite-sdk-go/go"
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
