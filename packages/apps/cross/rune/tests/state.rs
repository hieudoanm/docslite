use std::path::PathBuf;

use docslite::Db;
use docslite_compass::model;
use docslite_compass::state::State;
use serde_json::json;

/// Create a `.docslite` file with a couple of collections and return its path.
fn fixture_db() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.docslite");
    {
        let mut db = Db::open(&path).unwrap();
        db.insert("users", json!({"name": "ann", "age": 30}))
            .unwrap();
        db.insert("users", json!({"name": "bob", "age": 25}))
            .unwrap();
        db.insert("posts", json!({"title": "hello", "tags": ["a"]}))
            .unwrap();
    }
    (dir, path)
}

fn open_fixture() -> (tempfile::TempDir, State) {
    let (dir, path) = fixture_db();
    let mut s = State::new();
    s.open_path(path);
    assert!(s.error.is_none(), "open failed: {:?}", s.error);
    (dir, s)
}

#[test]
fn open_path_loads_collections() {
    let (_dir, s) = open_fixture();
    let names: Vec<&str> = s.collections.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, vec!["posts", "users"]);
    let users_count = s.collections.iter().find(|(n, _)| n == "users").unwrap().1;
    assert_eq!(users_count, 2);
    // First collection alphabetically becomes current.
    assert_eq!(s.current_collection.as_deref(), Some("posts"));
    assert_eq!(s.docs.len(), 1);
}

#[test]
fn select_collection_and_query() {
    let (_dir, mut s) = open_fixture();
    s.select_collection("users");
    assert_eq!(s.docs.len(), 2);
    assert!(s.columns.contains(&"_id".to_string()));
    assert!(s.columns.contains(&"name".to_string()));
    assert!(s.columns.contains(&"age".to_string()));

    // Filter narrows the result set.
    s.query = rune::TextEdit::new(r#"{"age": {"$gt": 26}}"#);
    s.run_query();
    assert_eq!(s.docs.len(), 1);
    assert_eq!(s.docs[0]["name"], json!("ann"));

    // Invalid filter surfaces an error and keeps prior docs.
    s.query = rune::TextEdit::new("{bad json");
    s.run_query();
    assert!(s.error.is_some());
}

#[test]
fn select_doc_loads_pretty_json() {
    let (_dir, mut s) = open_fixture();
    s.select_collection("users");
    let id = model::doc_id(&s.docs[0]);
    s.select_doc(&id);
    assert_eq!(s.selected_id.as_deref(), Some(id.as_str()));
    assert!(!s.dirty);
    let parsed: serde_json::Value = serde_json::from_str(&s.editor.text).unwrap();
    assert_eq!(parsed["_id"], json!(id));
}

#[test]
fn save_doc_replaces_document() {
    let (_dir, mut s) = open_fixture();
    s.select_collection("users");
    let id = model::doc_id(&s.docs[0]);
    s.select_doc(&id);
    s.editor = rune::TextEdit::new(r#"{"name": "ann", "age": 31, "extra": true}"#);
    s.editor_changed();
    assert!(s.dirty);
    s.save_doc();
    assert!(s.error.is_none(), "save failed: {:?}", s.error);
    assert!(!s.dirty);

    // Verify through a fresh Db handle.
    let path = s.db_path.clone().unwrap();
    drop(s);
    let db = Db::open(&path).unwrap();
    let doc = db
        .find_one("users", &json!({"name": "ann"}))
        .expect("ann should exist");
    assert_eq!(doc["age"], json!(31));
    assert_eq!(doc["extra"], json!(true));
    assert_eq!(doc["_id"], json!(id));
}

#[test]
fn save_doc_rejects_bad_json_and_id_tampering() {
    let (_dir, mut s) = open_fixture();
    s.select_collection("users");
    let id = model::doc_id(&s.docs[0]);
    s.select_doc(&id);

    s.editor = rune::TextEdit::new("{nope");
    s.save_doc();
    assert!(s.error.is_some());
    assert!(s.dirty || !s.editor.text.is_empty());

    // A different _id in the editor is overridden back to the stored id.
    s.editor = rune::TextEdit::new(r#"{"_id": "hacked", "name": "x"}"#);
    s.save_doc();
    assert!(s.error.is_none(), "save failed: {:?}", s.error);
    let path = s.db_path.clone().unwrap();
    drop(s);
    let db = Db::open(&path).unwrap();
    assert!(db.find_one("users", &json!({"_id": "hacked"})).is_none());
    assert!(db.find_one("users", &json!({"_id": id})).is_some());
}

#[test]
fn new_doc_inserts_and_selects() {
    let (_dir, mut s) = open_fixture();
    s.select_collection("users");
    let before = s.docs.len();
    s.new_doc();
    assert!(s.error.is_none(), "insert failed: {:?}", s.error);
    assert_eq!(s.docs.len(), before + 1);
    assert!(s.selected_id.is_some());
    // The new doc is an empty object.
    let id = s.selected_id.clone().unwrap();
    let doc = s.docs.iter().find(|d| model::doc_id(d) == id).unwrap();
    assert_eq!(doc.as_object().unwrap().len(), 1); // only _id
}

#[test]
fn delete_doc_removes_it() {
    let (_dir, mut s) = open_fixture();
    s.select_collection("users");
    let id = model::doc_id(&s.docs[0]);
    s.select_doc(&id);
    s.request_delete();
    assert_eq!(s.delete_id.as_deref(), Some(id.as_str()));
    s.confirm_delete();
    assert!(s.delete_id.is_none());
    assert!(s.error.is_none(), "delete failed: {:?}", s.error);
    assert!(s.docs.iter().all(|d| model::doc_id(d) != id));
}

#[test]
fn sort_docs_orders_by_column() {
    let (_dir, mut s) = open_fixture();
    s.select_collection("users");
    // users were inserted ann(30), bob(25) — default order is insertion.
    s.sort_docs("age", rune_kit::SortDir::Ascending);
    assert_eq!(s.docs[0]["name"], json!("bob"));
    assert_eq!(s.docs[1]["name"], json!("ann"));
    s.sort_docs("age", rune_kit::SortDir::Descending);
    assert_eq!(s.docs[0]["name"], json!("ann"));
}

#[test]
fn query_limit_caps_results() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("many.docslite");
    {
        let mut db = Db::open(&path).unwrap();
        for i in 0..600 {
            db.insert("items", json!({"n": i})).unwrap();
        }
    }
    let mut s = State::new();
    s.open_path(path);
    s.select_collection("items");
    assert_eq!(s.docs.len(), 500);
}

#[test]
fn notice_expires_via_poll() {
    let (_dir, mut s) = open_fixture();
    s.select_collection("users");
    assert!(s.notice.is_some());
    // Force-expire by backdating.
    if let Some((_, at)) = &mut s.notice {
        *at = std::time::Instant::now() - std::time::Duration::from_secs(10);
    }
    assert!(s.poll());
    assert!(s.notice.is_none());
}
