//! `docslite-sdk-wasm` — docslite for the browser/Node via `wasm-bindgen`.
//!
//! `wasm32-unknown-unknown` has no filesystem, so the SDK keeps one
//! in-memory `Db` (`Db::memory()`): `open(seed_json)` creates it (optionally
//! seeded from a docslite JSON export), the CRUD/query exports run against
//! it, and `export()` returns the JSON to persist wherever you like.
//!
//! Every export returns a `JsValue` string holding serialized JSON —
//! consumers `JSON.parse` them. Failures come back as `{"error": "..."}`.

use std::cell::RefCell;

use serde_json::{Value, json};
use wasm_bindgen::prelude::*;

thread_local! {
    static DB: RefCell<Option<docslite::Db>> = const { RefCell::new(None) };
}

fn to_js(v: Value) -> JsValue {
    match serde_json::to_string(&v) {
        Ok(s) => JsValue::from_str(&s),
        Err(_) => JsValue::NULL,
    }
}

fn parse(s: &str) -> Result<Value, String> {
    serde_json::from_str(s.trim()).map_err(|e| e.to_string())
}

fn with_db(f: impl FnOnce(&mut docslite::Db) -> Result<Value, String>) -> JsValue {
    DB.with(|slot| {
        let mut guard = slot.borrow_mut();
        let db = guard.get_or_insert_with(docslite::Db::memory);
        match f(db) {
            Ok(v) => to_js(v),
            Err(e) => to_js(json!({ "error": e })),
        }
    })
}

fn io_err(e: std::io::Error) -> String {
    e.to_string()
}

fn utility(f: impl FnOnce() -> Result<Value, String>) -> JsValue {
    match f() {
        Ok(v) => to_js(v),
        Err(e) => to_js(json!({ "error": e })),
    }
}

fn find_opts_from(v: &Value) -> Result<docslite::FindOpts, String> {
    let mut opts = docslite::FindOpts::default();
    if let Some(obj) = v.as_object() {
        if let Some(sort) = obj.get("sort").and_then(Value::as_array) {
            for pair in sort {
                let arr = pair.as_array().ok_or("sort entries must be [path, asc]")?;
                let path = arr[0].as_str().ok_or("sort path must be a string")?;
                let asc = arr.get(1).and_then(Value::as_bool).unwrap_or(true);
                opts.sort.push((path.to_owned(), asc));
            }
        }
        opts.skip = obj.get("skip").and_then(Value::as_u64).unwrap_or(0) as usize;
        opts.limit = obj.get("limit").and_then(Value::as_u64).map(|n| n as usize);
        opts.projection = obj.get("projection").cloned();
    }
    Ok(opts)
}

/// Create (or reset) the in-memory database. `seed_json` may be "" for an
/// empty DB or a docslite JSON export (`{"coll": [doc, ...]}`) to import.
#[wasm_bindgen]
pub fn open(seed_json: &str) -> JsValue {
    DB.with(|slot| {
        let mut guard = slot.borrow_mut();
        let mut db = docslite::Db::memory();
        if !seed_json.trim().is_empty() {
            match parse(seed_json).and_then(|v| {
                db.import(&v).map_err(io_err)?;
                Ok(())
            }) {
                Ok(()) => {}
                Err(e) => return to_js(json!({ "error": e })),
            }
        }
        *guard = Some(db);
        to_js(json!({ "ok": true }))
    })
}

/// Insert one document; returns its `_id`.
#[wasm_bindgen]
pub fn insert(collection: &str, doc_json: &str) -> JsValue {
    with_db(|db| {
        let doc = parse(doc_json)?;
        db.insert(collection, doc)
            .map(|id| json!(id))
            .map_err(io_err)
    })
}

/// Insert an array of documents; returns their `_id`s.
#[wasm_bindgen]
pub fn insert_many(collection: &str, docs_json: &str) -> JsValue {
    with_db(|db| {
        let docs = parse(docs_json)?;
        let arr = docs.as_array().ok_or("expected a JSON array")?;
        db.insert_many(collection, arr.clone())
            .map(|ids| json!(ids))
            .map_err(io_err)
    })
}

/// Find documents matching a filter; returns a JSON array.
#[wasm_bindgen]
pub fn find(collection: &str, filter_json: &str) -> JsValue {
    with_db(|db| {
        let filter = parse(filter_json)?;
        Ok(json!(db.find(collection, &filter)))
    })
}

/// Find with options; `opts_json` = `{"sort":[["f",true]],"skip":0,"limit":N,"projection":{...}}`.
#[wasm_bindgen]
pub fn find_opts(collection: &str, filter_json: &str, opts_json: &str) -> JsValue {
    with_db(|db| {
        let filter = parse(filter_json)?;
        let opts_v = parse(opts_json)?;
        let opts = find_opts_from(&opts_v)?;
        Ok(json!(db.find_opts(collection, &filter, &opts)))
    })
}

/// First matching document, or null.
#[wasm_bindgen]
pub fn find_one(collection: &str, filter_json: &str) -> JsValue {
    with_db(|db| {
        let filter = parse(filter_json)?;
        Ok(match db.find_one(collection, &filter) {
            Some(d) => json!(d),
            None => Value::Null,
        })
    })
}

/// Count documents matching a filter.
#[wasm_bindgen]
pub fn count(collection: &str, filter_json: &str) -> JsValue {
    with_db(|db| {
        let filter = parse(filter_json)?;
        Ok(json!(db.count(collection, &filter)))
    })
}

/// Distinct values of a (dotted) field across the collection.
#[wasm_bindgen]
pub fn distinct(collection: &str, field: &str) -> JsValue {
    with_db(|db| Ok(json!(db.distinct(collection, field))))
}

/// Update the first match; returns true/false.
#[wasm_bindgen]
pub fn update(collection: &str, filter_json: &str, update_json: &str) -> JsValue {
    with_db(|db| {
        let filter = parse(filter_json)?;
        let update = parse(update_json)?;
        db.update(collection, &filter, &update)
            .map(|b| json!(b))
            .map_err(io_err)
    })
}

/// Update every match; returns the number updated.
#[wasm_bindgen]
pub fn update_many(collection: &str, filter_json: &str, update_json: &str) -> JsValue {
    with_db(|db| {
        let filter = parse(filter_json)?;
        let update = parse(update_json)?;
        db.update_many(collection, &filter, &update)
            .map(|n| json!(n))
            .map_err(io_err)
    })
}

/// Upsert: update the first match, or insert a doc built from the filter +
/// update when nothing matches. Returns the new `_id`, or null on update.
#[wasm_bindgen]
pub fn upsert(collection: &str, filter_json: &str, update_json: &str) -> JsValue {
    with_db(|db| {
        let filter = parse(filter_json)?;
        let update = parse(update_json)?;
        db.upsert(collection, &filter, &update)
            .map(|id| match id {
                Some(id) => json!(id),
                None => Value::Null,
            })
            .map_err(io_err)
    })
}

/// Replace the first matching document wholesale; returns true/false.
#[wasm_bindgen]
pub fn replace_one(collection: &str, filter_json: &str, doc_json: &str) -> JsValue {
    with_db(|db| {
        let filter = parse(filter_json)?;
        let doc = parse(doc_json)?;
        db.replace_one(collection, &filter, doc)
            .map(|b| json!(b))
            .map_err(io_err)
    })
}

/// Remove documents matching a filter; returns the count removed.
#[wasm_bindgen]
pub fn remove(collection: &str, filter_json: &str) -> JsValue {
    with_db(|db| {
        let filter = parse(filter_json)?;
        db.remove(collection, &filter)
            .map(|n| json!(n))
            .map_err(io_err)
    })
}

/// List collection names.
#[wasm_bindgen]
pub fn collections() -> JsValue {
    with_db(|db| Ok(json!(db.collections())))
}

/// Drop a whole collection; returns true/false.
#[wasm_bindgen]
pub fn drop_collection(collection: &str) -> JsValue {
    with_db(|db| {
        db.drop_collection(collection)
            .map(|b| json!(b))
            .map_err(io_err)
    })
}

/// Export the whole database as a docslite JSON object.
#[wasm_bindgen]
pub fn export_db() -> JsValue {
    with_db(|db| Ok(json!(db.export())))
}

/// Import a docslite JSON export, merging by `_id`; returns docs imported.
#[wasm_bindgen]
pub fn import_db(data_json: &str) -> JsValue {
    with_db(|db| {
        let data = parse(data_json)?;
        db.import(&data).map(|n| json!(n)).map_err(io_err)
    })
}

/// Convert a JSON document string to XML; returns the XML as a JSON string.
#[wasm_bindgen]
pub fn json_to_xml(doc_json: &str, root_name: &str) -> JsValue {
    utility(|| {
        let doc = parse(doc_json)?;
        docslite::json_to_xml(&doc, root_name)
            .map(|xml| json!(xml))
            .map_err(io_err)
    })
}

/// Convert XML to a JSON value. `infer_scalars` controls booleans/null/number inference.
#[wasm_bindgen]
pub fn xml_to_json(xml: &str, infer_scalars: bool) -> JsValue {
    utility(|| docslite::xml_to_json_with_options(xml, infer_scalars).map_err(io_err))
}

/// Generate a draft 2020-12 JSON Schema from a JSON document string.
#[wasm_bindgen]
pub fn generate_json_schema(doc_json: &str) -> JsValue {
    utility(|| {
        let doc = parse(doc_json)?;
        Ok(docslite::generate_json_schema(&doc))
    })
}

/// Validate a JSON document string against a JSON Schema string; returns a report object.
#[wasm_bindgen]
pub fn validate_json_schema(schema_json: &str, doc_json: &str) -> JsValue {
    utility(|| {
        let schema = parse(schema_json)?;
        let doc = parse(doc_json)?;
        docslite::validate_json_schema(&schema, &doc).map_err(io_err)
    })
}
