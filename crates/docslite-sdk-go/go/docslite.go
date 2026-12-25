// Package docslite provides Go bindings for docslite-core via cgo.
//
// The cgo link needs the Rust staticlib in lib/. Run `go generate ./...`
// once (in this directory) to fetch the prebuilt library for your platform
// from the latest GitHub release — or to copy a local
// `cargo build --release -p docslite-sdk-go` output when working inside the
// docslite repo.
//
//go:generate go run ./cmd/fetch
package docslite

/*
#cgo LDFLAGS: -L${SRCDIR}/lib -ldocslite_sdk_go
#cgo linux LDFLAGS: -ldl -lpthread -lm
#include <stdlib.h>

void* docslite_open(const char* path);
void* docslite_open_memory(void);
void docslite_close(void* db);
char* docslite_exec(void* db, const char* request_json);
char* docslite_last_error(void);
void docslite_free_string(char* s);
*/
import "C"

import (
	"encoding/json"
	"errors"
	"sync"
	"unsafe"
)

// Db is a handle to an open database. Not safe for concurrent use; wrap
// with a mutex if shared across goroutines.
type Db struct {
	p  unsafe.Pointer
	mu sync.Mutex
}

// Open opens (or creates) a file-backed .docslite database.
func Open(path string) (*Db, error) {
	cpath := C.CString(path)
	defer C.free(unsafe.Pointer(cpath))
	p := C.docslite_open(cpath)
	if p == nil {
		return nil, errors.New(lastError())
	}
	return &Db{p: p}, nil
}

// Memory returns an in-memory database (nothing is persisted).
func Memory() *Db {
	return &Db{p: C.docslite_open_memory()}
}

// Close releases the database handle.
func (d *Db) Close() {
	if d.p != nil {
		C.docslite_close(d.p)
		d.p = nil
	}
}

func lastError() string {
	s := C.docslite_last_error()
	if s == nil {
		return "unknown error"
	}
	defer C.docslite_free_string(s)
	return C.GoString(s)
}

// call dispatches one JSON request and returns the raw JSON response.
func (d *Db) call(req map[string]any) (json.RawMessage, error) {
	d.mu.Lock()
	defer d.mu.Unlock()
	if d.p == nil {
		return nil, errors.New("docslite: database is closed")
	}
	b, err := json.Marshal(req)
	if err != nil {
		return nil, err
	}
	cs := C.CString(string(b))
	defer C.free(unsafe.Pointer(cs))
	out := C.docslite_exec(d.p, cs)
	if out == nil {
		return nil, errors.New("docslite: null response")
	}
	defer C.docslite_free_string(out)
	raw := json.RawMessage(C.GoString(out))
	var probe struct {
		Error string `json:"error"`
	}
	if err := json.Unmarshal(raw, &probe); err == nil && probe.Error != "" {
		return nil, errors.New(probe.Error)
	}
	return raw, nil
}

func unmarshal[T any](raw json.RawMessage) (T, error) {
	var v T
	err := json.Unmarshal(raw, &v)
	return v, err
}

func callJSON[T any](d *Db, req map[string]any) (T, error) {
	raw, err := d.call(req)
	if err != nil {
		var zero T
		return zero, err
	}
	return unmarshal[T](raw)
}

// FindOpts mirrors docslite-core FindOpts.
type FindOpts struct {
	Sort       map[string]int // field -> 1 (asc) or -1 (desc)
	Skip       int
	Limit      int // <=0 means no limit
	Projection any // inclusion/exclusion document, nil for none
}

func (o *FindOpts) request() map[string]any {
	r := map[string]any{}
	if o == nil {
		return r
	}
	if len(o.Sort) > 0 {
		r["sort"] = o.Sort
	}
	if o.Skip > 0 {
		r["skip"] = o.Skip
	}
	if o.Limit > 0 {
		r["limit"] = o.Limit
	}
	if o.Projection != nil {
		r["projection"] = o.Projection
	}
	return r
}

// Insert adds a document to collection, returning its _id.
func (d *Db) Insert(collection string, doc any) (string, error) {
	return callJSON[string](d, map[string]any{"op": "insert", "collection": collection, "doc": doc})
}

// InsertMany adds documents, returning their _ids.
func (d *Db) InsertMany(collection string, docs []any) ([]string, error) {
	return callJSON[[]string](d, map[string]any{"op": "insert_many", "collection": collection, "docs": docs})
}

// Find returns documents matching filter.
func (d *Db) Find(collection string, filter any) ([]map[string]any, error) {
	return callJSON[[]map[string]any](d, map[string]any{"op": "find", "collection": collection, "filter": filter})
}

// FindWithOpts returns documents matching filter with sort/skip/limit/projection.
func (d *Db) FindWithOpts(collection string, filter any, opts *FindOpts) ([]map[string]any, error) {
	req := map[string]any{"op": "find_opts", "collection": collection, "filter": filter}
	for k, v := range opts.request() {
		req[k] = v
	}
	return callJSON[[]map[string]any](d, req)
}

// FindOne returns the first matching document, or ok=false.
func (d *Db) FindOne(collection string, filter any) (map[string]any, bool, error) {
	raw, err := d.call(map[string]any{"op": "find_one", "collection": collection, "filter": filter})
	if err != nil {
		return nil, false, err
	}
	var doc map[string]any
	if err := json.Unmarshal(raw, &doc); err != nil || doc == nil {
		return nil, false, nil
	}
	return doc, true, nil
}

// Distinct returns unique values of field in collection.
func (d *Db) Distinct(collection, field string) ([]any, error) {
	return callJSON[[]any](d, map[string]any{"op": "distinct", "collection": collection, "field": field})
}

// Update applies an update document to all matches; returns count.
func (d *Db) Update(collection string, filter, update any) (int64, error) {
	return callJSON[int64](d, map[string]any{"op": "update_many", "collection": collection, "filter": filter, "update": update})
}

// UpdateOne applies an update document to the first match; returns ok.
func (d *Db) UpdateOne(collection string, filter, update any) (bool, error) {
	return callJSON[bool](d, map[string]any{"op": "update", "collection": collection, "filter": filter, "update": update})
}

// Upsert updates the first match or inserts; returns (id, inserted).
func (d *Db) Upsert(collection string, filter, update any) (string, bool, error) {
	raw, err := d.call(map[string]any{"op": "upsert", "collection": collection, "filter": filter, "update": update})
	if err != nil {
		return "", false, err
	}
	var id string
	if json.Unmarshal(raw, &id) == nil && id != "" {
		return id, true, nil
	}
	return "", false, nil
}

// ReplaceOne replaces the first matching document; returns ok.
func (d *Db) ReplaceOne(collection string, filter, doc any) (bool, error) {
	return callJSON[bool](d, map[string]any{"op": "replace_one", "collection": collection, "filter": filter, "doc": doc})
}

// Remove deletes all matches; returns count.
func (d *Db) Remove(collection string, filter any) (int64, error) {
	return callJSON[int64](d, map[string]any{"op": "remove", "collection": collection, "filter": filter})
}

// RemoveOne deletes the first match; returns ok.
func (d *Db) RemoveOne(collection string, filter any) (bool, error) {
	return callJSON[bool](d, map[string]any{"op": "remove_one", "collection": collection, "filter": filter})
}

// DropCollection deletes a whole collection.
func (d *Db) DropCollection(collection string) (bool, error) {
	return callJSON[bool](d, map[string]any{"op": "drop", "collection": collection})
}

// Count returns the number of matches.
func (d *Db) Count(collection string, filter any) (int64, error) {
	return callJSON[int64](d, map[string]any{"op": "count", "collection": collection, "filter": filter})
}

// Collections lists collection names.
func (d *Db) Collections() ([]string, error) {
	return callJSON[[]string](d, map[string]any{"op": "collections"})
}

// Export returns the whole database as a JSON document.
func (d *Db) Export() (json.RawMessage, error) {
	return d.call(map[string]any{"op": "export"})
}

// Import merges a JSON export into the database and returns documents written.
func (d *Db) Import(data json.RawMessage) (int64, error) {
	return callJSON[int64](d, map[string]any{"op": "import", "collection": "", "data": json.RawMessage(data)})
}

// Compact rewrites the file in compact form (no-op for in-memory DBs).
func (d *Db) Compact() error {
	_, err := d.call(map[string]any{"op": "compact", "collection": ""})
	return err
}

func utility(req map[string]any) (json.RawMessage, error) {
	db := Memory()
	defer db.Close()
	return db.call(req)
}

// JSONToXML converts a JSON-compatible value to data-shaped XML. An empty
// root uses "root".
func JSONToXML(doc any, root string) (string, error) {
	if root == "" {
		root = "root"
	}
	raw, err := utility(map[string]any{"op": "json_to_xml", "doc": doc, "root": root})
	if err != nil {
		return "", err
	}
	return unmarshal[string](raw)
}

// XMLToJSON converts data-shaped XML to a JSON object keyed by its root name.
// inferScalars controls boolean/null/number inference for XML text.
func XMLToJSON(xml string, inferScalars bool) (map[string]any, error) {
	raw, err := utility(map[string]any{"op": "xml_to_json", "xml": xml, "infer_scalars": inferScalars})
	if err != nil {
		return nil, err
	}
	return unmarshal[map[string]any](raw)
}

// GenerateJSONSchema infers a draft 2020-12 JSON Schema from doc.
func GenerateJSONSchema(doc any) (map[string]any, error) {
	raw, err := utility(map[string]any{"op": "schema_generate", "doc": doc})
	if err != nil {
		return nil, err
	}
	return unmarshal[map[string]any](raw)
}

// SchemaValidationError is one JSON Schema validation failure.
type SchemaValidationError struct {
	Path    string `json:"path"`
	Message string `json:"message"`
}

// SchemaValidationReport is returned by ValidateJSONSchema.
type SchemaValidationReport struct {
	Valid  bool                    `json:"valid"`
	Errors []SchemaValidationError `json:"errors"`
}

// ValidateJSONSchema validates doc against schema and returns every validation error.
func ValidateJSONSchema(schema, doc any) (SchemaValidationReport, error) {
	raw, err := utility(map[string]any{"op": "schema_validate", "schema": schema, "doc": doc})
	if err != nil {
		return SchemaValidationReport{}, err
	}
	return unmarshal[SchemaValidationReport](raw)
}
