package docslite

import "testing"

func TestMemoryRoundTrip(t *testing.T) {
	db := Memory()
	defer db.Close()

	id, err := db.Insert("users", map[string]any{"name": "Ada", "age": 36})
	if err != nil || id == "" {
		t.Fatalf("Insert: id=%q err=%v", id, err)
	}

	docs, err := db.Find("users", map[string]any{"age": map[string]any{"$gte": 30}})
	if err != nil || len(docs) != 1 {
		t.Fatalf("Find: docs=%v err=%v", docs, err)
	}

	n, err := db.Update("users", map[string]any{"name": "Ada"}, map[string]any{"$set": map[string]any{"vip": true}})
	if err != nil || n != 1 {
		t.Fatalf("Update: n=%d err=%v", n, err)
	}

	cols, err := db.Collections()
	if err != nil || len(cols) != 1 || cols[0] != "users" {
		t.Fatalf("Collections: %v err=%v", cols, err)
	}

	if _, err := db.Remove("users", map[string]any{}); err != nil {
		t.Fatalf("Remove: %v", err)
	}
	c, err := db.Count("users", map[string]any{})
	if err != nil || c != 0 {
		t.Fatalf("Count after remove: %d err=%v", c, err)
	}
}

func TestOpenFile(t *testing.T) {
	path := t.TempDir() + "/test.docslite"
	db, err := Open(path)
	if err != nil {
		t.Fatalf("Open: %v", err)
	}
	if _, err := db.Insert("c", map[string]any{"x": 1}); err != nil {
		t.Fatalf("Insert: %v", err)
	}
	db.Close()

	db2, err := Open(path)
	if err != nil {
		t.Fatalf("reopen: %v", err)
	}
	defer db2.Close()
	docs, err := db2.Find("c", map[string]any{})
	if err != nil || len(docs) != 1 {
		t.Fatalf("Find after reopen: %v err=%v", docs, err)
	}
}
