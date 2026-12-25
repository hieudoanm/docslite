//! C ABI for `docslite-core`, consumed by the Go SDK (`go/`) via cgo.
//!
//! All data crosses the boundary as JSON: requests are
//! `{"op": "...", ...args}` objects, responses are JSON values, and failures
//! come back as `{"error": "..."}` — the same convention as `@docslite/sdk`.
//!
//! ```c
//! void* docslite_open(const char* path);        // NULL on error
//! void* docslite_open_memory(void);
//! void  docslite_close(void* db);
//! char* docslite_exec(void* db, const char* request_json); // caller frees
//! char* docslite_last_error(void);              // caller frees
//! void  docslite_free_string(char* s);
//! ```

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::ptr;

use docslite::{Db, FindOpts};
use serde_json::{Value, json};

static LAST_ERROR: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

fn set_error(msg: &str) {
    if let Ok(mut e) = LAST_ERROR.lock() {
        *e = msg.to_string();
    }
}

fn json_out(v: Value) -> *mut c_char {
    CString::new(v.to_string()).unwrap_or_default().into_raw()
}

fn err_out(msg: impl std::fmt::Display) -> *mut c_char {
    json_out(json!({ "error": msg.to_string() }))
}

fn cstr<'a>(p: *const c_char) -> Option<&'a str> {
    if p.is_null() {
        return None;
    }
    unsafe { CStr::from_ptr(p) }.to_str().ok()
}

fn parse(s: Option<&str>) -> Result<Value, String> {
    serde_json::from_str(s.unwrap_or("{}")).map_err(|e| e.to_string())
}

fn req_str<'a>(req: &'a Value, key: &str) -> Result<&'a str, String> {
    req.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing string field {key:?}"))
}

fn req_val(req: &Value, key: &str) -> Result<Value, String> {
    req.get(key)
        .cloned()
        .ok_or_else(|| format!("missing field {key:?}"))
}

/// `{"field": 1|-1}` object → `FindOpts::sort`.
fn parse_sort(v: &Value) -> Result<Vec<(String, bool)>, String> {
    let obj = v
        .as_object()
        .ok_or_else(|| "sort must be an object".to_string())?;
    Ok(obj
        .iter()
        .map(|(f, d)| (f.clone(), d.as_i64().map(|n| n >= 0).unwrap_or(true)))
        .collect())
}

fn find_opts_from(req: &Value) -> Result<FindOpts, String> {
    Ok(FindOpts {
        sort: match req.get("sort") {
            Some(v) if !v.is_null() => parse_sort(v)?,
            _ => Vec::new(),
        },
        skip: req.get("skip").and_then(Value::as_u64).unwrap_or(0) as usize,
        limit: req.get("limit").and_then(Value::as_u64).map(|n| n as usize),
        projection: req.get("projection").filter(|v| !v.is_null()).cloned(),
    })
}

fn run(db: &mut Db, req: &Value) -> Result<Value, String> {
    let op = req_str(req, "op")?;
    let collection = req.get("collection").and_then(Value::as_str).unwrap_or("");
    let filter = req_val(req, "filter").unwrap_or_else(|_| json!({}));

    Ok(match op {
        "insert" => json!(
            db.insert(collection, req_val(req, "doc")?)
                .map_err(|e| e.to_string())?
        ),
        "insert_many" => {
            let docs = req_val(req, "docs")?;
            let arr = docs.as_array().cloned().unwrap_or_default();
            json!(db.insert_many(collection, arr).map_err(|e| e.to_string())?)
        }
        "find" => json!(db.find(collection, &filter)),
        "find_opts" => json!(db.find_opts(collection, &filter, &find_opts_from(req)?)),
        "find_one" => match db.find_one(collection, &filter) {
            Some(d) => d,
            None => Value::Null,
        },
        "distinct" => json!(db.distinct(collection, req_str(req, "field")?)),
        "update" => json!(
            db.update(collection, &filter, &req_val(req, "update")?)
                .map_err(|e| e.to_string())?
        ),
        "update_many" => json!(
            db.update_many(collection, &filter, &req_val(req, "update")?)
                .map_err(|e| e.to_string())?
        ),
        "upsert" => match db
            .upsert(collection, &filter, &req_val(req, "update")?)
            .map_err(|e| e.to_string())?
        {
            Some(id) => json!(id),
            None => Value::Null,
        },
        "replace_one" => json!(
            db.replace_one(collection, &filter, req_val(req, "doc")?)
                .map_err(|e| e.to_string())?
        ),
        "remove" => json!(db.remove(collection, &filter).map_err(|e| e.to_string())?),
        "remove_one" => json!(
            db.remove_one(collection, &filter)
                .map_err(|e| e.to_string())?
        ),
        "drop" | "drop_collection" => {
            json!(db.drop_collection(collection).map_err(|e| e.to_string())?)
        }
        "count" => json!(db.count(collection, &filter)),
        "collections" => {
            json!(
                db.collections()
                    .iter()
                    .map(|c| c.to_string())
                    .collect::<Vec<_>>()
            )
        }
        "export" => db.export(),
        "import" => json!(
            db.import(&req_val(req, "data")?)
                .map_err(|e| e.to_string())?
        ),
        "compact" => {
            db.compact().map_err(|e| e.to_string())?;
            json!(true)
        }
        "json_to_xml" => {
            let root = req.get("root").and_then(Value::as_str).unwrap_or("root");
            json!(docslite::json_to_xml(&req_val(req, "doc")?, root).map_err(|e| e.to_string())?)
        }
        "xml_to_json" => {
            let infer = req
                .get("infer_scalars")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            docslite::xml_to_json_with_options(req_str(req, "xml")?, infer)
                .map_err(|e| e.to_string())?
        }
        "schema_generate" => docslite::generate_json_schema(&req_val(req, "doc")?),
        "schema_validate" => {
            docslite::validate_json_schema(&req_val(req, "schema")?, &req_val(req, "doc")?)
                .map_err(|e| e.to_string())?
        }
        other => return Err(format!("unknown op {other:?}")),
    })
}

/// # Safety
/// `path` must be a valid NUL-terminated C string or null.
#[no_mangle]
pub unsafe extern "C" fn docslite_open(path: *const c_char) -> *mut c_void {
    let Some(path) = cstr(path) else {
        set_error("null path");
        return ptr::null_mut();
    };
    match catch_unwind(AssertUnwindSafe(|| Db::open(Path::new(path)))) {
        Ok(Ok(db)) => Box::into_raw(Box::new(db)) as *mut c_void,
        Ok(Err(e)) => {
            set_error(&e.to_string());
            ptr::null_mut()
        }
        Err(_) => {
            set_error("panic while opening database");
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "C" fn docslite_open_memory() -> *mut c_void {
    Box::into_raw(Box::new(Db::memory())) as *mut c_void
}

/// # Safety
/// `db` must be a handle from `docslite_open`/`docslite_open_memory`, not
/// already closed, and not used concurrently.
#[no_mangle]
pub unsafe extern "C" fn docslite_close(db: *mut c_void) {
    if !db.is_null() {
        drop(Box::from_raw(db as *mut Db));
    }
}

/// # Safety
/// `db` must be a live handle and `request` a valid NUL-terminated C string
/// or null; the handle must not be used concurrently.
#[no_mangle]
pub unsafe extern "C" fn docslite_exec(db: *mut c_void, request: *const c_char) -> *mut c_char {
    if db.is_null() {
        return err_out("null database handle");
    }
    let req = match parse(cstr(request)) {
        Ok(v) => v,
        Err(e) => return err_out(format!("bad request JSON: {e}")),
    };
    let db = &mut *(db as *mut Db);
    match catch_unwind(AssertUnwindSafe(|| run(db, &req))) {
        Ok(Ok(v)) => json_out(v),
        Ok(Err(e)) => err_out(e),
        Err(_) => err_out("panic during exec"),
    }
}

#[no_mangle]
pub extern "C" fn docslite_last_error() -> *mut c_char {
    let msg = LAST_ERROR.lock().map(|e| e.clone()).unwrap_or_default();
    CString::new(msg).unwrap_or_default().into_raw()
}

/// # Safety
/// `s` must be a pointer previously returned by this library (or null).
#[no_mangle]
pub unsafe extern "C" fn docslite_free_string(s: *mut c_char) {
    if !s.is_null() {
        drop(CString::from_raw(s));
    }
}
