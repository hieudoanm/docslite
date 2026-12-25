package docslite

import (
	"strings"
	"testing"
)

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

	if exported, err := db.Export(); err != nil {
		t.Fatalf("Export: %v", err)
	} else {
		db2 := Memory()
		defer db2.Close()
		if n, err := db2.Import(exported); err != nil || n != 1 {
			t.Fatalf("Import: n=%d err=%v", n, err)
		}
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

func TestDataUtilities(t *testing.T) {
	xml, err := JSONToXML(map[string]any{"user": map[string]any{"name": "Ada", "age": 36}}, "user")
	if err != nil {
		t.Fatalf("JSONToXML: %v", err)
	}
	if !strings.Contains(xml, "<name>Ada</name>") || !strings.Contains(xml, "<age>36</age>") {
		t.Fatalf("JSONToXML output: %s", xml)
	}

	converted, err := XMLToJSON("<user><age>36</age></user>", true)
	if err != nil {
		t.Fatalf("XMLToJSON: %v", err)
	}
	user, ok := converted["user"].(map[string]any)
	if !ok || user["age"] != float64(36) {
		t.Fatalf("XMLToJSON output: %#v", converted)
	}

	schema, err := GenerateJSONSchema(map[string]any{"age": 36})
	if err != nil || schema["type"] != "object" {
		t.Fatalf("GenerateJSONSchema: %#v err=%v", schema, err)
	}
	report, err := ValidateJSONSchema(schema, map[string]any{"age": "bad"})
	if err != nil {
		t.Fatalf("ValidateJSONSchema: %v", err)
	}
	if report.Valid || len(report.Errors) == 0 {
		t.Fatalf("ValidateJSONSchema report: %#v", report)
	}
}
