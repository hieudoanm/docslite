use docslite_compass::model;
use serde_json::{Value, json};

fn doc(fields: &[(&str, Value)]) -> Value {
    let mut map = serde_json::Map::new();
    for (k, v) in fields {
        map.insert((*k).to_string(), v.clone());
    }
    Value::Object(map)
}

#[test]
fn doc_id_prefers_string_ids() {
    assert_eq!(model::doc_id(&json!({"_id": "abc", "x": 1})), "abc");
    assert_eq!(model::doc_id(&json!({"_id": 42})), "42");
    assert_eq!(model::doc_id(&json!({"x": 1})), "");
    assert_eq!(model::doc_id(&json!({"_id": null})), "");
}

#[test]
fn compact_and_pretty_render() {
    let v = json!({"b": 1, "a": [true, null]});
    // serde_json::Map keeps keys sorted.
    assert_eq!(model::compact(&v), r#"{"a":[true,null],"b":1}"#);
    let pretty = model::pretty(&v);
    assert!(pretty.contains('\n'));
    assert!(pretty.contains("\"b\": 1"));
}

#[test]
fn data_columns_is_ordered_union_without_id() {
    let docs = vec![
        doc(&[
            ("_id", json!("a")),
            ("name", json!("ann")),
            ("age", json!(30)),
        ]),
        doc(&[
            ("_id", json!("b")),
            ("name", json!("bob")),
            ("city", json!("oslo")),
        ]),
    ];
    // Keys come out in serde_json's sorted order per document.
    assert_eq!(model::data_columns(&docs), vec!["age", "name", "city"]);
    assert_eq!(model::columns(&docs), vec!["_id", "age", "name", "city"]);
}

#[test]
fn data_columns_caps_at_max() {
    let keys: Vec<String> = (0..model::MAX_DATA_COLUMNS + 3)
        .map(|i| format!("k{i}"))
        .collect();
    let mut map = serde_json::Map::new();
    map.insert("_id".into(), json!("x"));
    for k in &keys {
        map.insert(k.clone(), json!(1));
    }
    let cols = model::data_columns(&[Value::Object(map)]);
    assert_eq!(cols.len(), model::MAX_DATA_COLUMNS);
}

#[test]
fn cell_text_renders_and_truncates() {
    let d = json!({"_id": "id1", "name": "a".repeat(60), "tags": ["x", "y"], "n": 7});
    assert_eq!(model::cell_text(&d, "_id"), "id1");
    let name = model::cell_text(&d, "name");
    assert!(name.ends_with('…'));
    assert_eq!(name.chars().count(), model::CELL_PREVIEW);
    assert_eq!(model::cell_text(&d, "tags"), r#"["x","y"]"#);
    assert_eq!(model::cell_text(&d, "n"), "7");
    assert_eq!(model::cell_text(&d, "missing"), "");
}

#[test]
fn truncate_is_char_safe() {
    let s = "héllo wörld";
    let t = model::truncate(s, 5);
    assert_eq!(t.chars().count(), 5);
    assert!(t.ends_with('…'));
    assert_eq!(model::truncate("short", 10), "short");
}

#[test]
fn parse_document_requires_object() {
    assert!(model::parse_document("{\"a\": 1}").is_ok());
    assert!(model::parse_document("[1,2]").is_err());
    assert!(model::parse_document("42").is_err());
    assert!(model::parse_document("{bad").is_err());
    assert!(model::parse_document("").is_err());
}

#[test]
fn with_stored_id_restores_id() {
    let edited = json!({"_id": "other", "x": 1});
    let fixed = model::with_stored_id(edited, "real-id");
    assert_eq!(fixed["_id"], json!("real-id"));
    assert_eq!(fixed["x"], json!(1));

    let no_id = json!({"x": 2});
    let fixed = model::with_stored_id(no_id, "real-id");
    assert_eq!(fixed["_id"], json!("real-id"));
}
