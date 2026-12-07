use redb::{ReadableDatabase, ReadableTable};
use regex::Regex;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// redb table: key = "<collection>\u{1}<idx:012>", value = document JSON.
const DOCS_TABLE: redb::TableDefinition<&str, &str> = redb::TableDefinition::new("docs");

#[derive(Clone, Copy, PartialEq)]
enum Format {
    /// Pretty-printed JSON file (legacy / non-.docslite paths).
    Json,
    /// redb binary store — the `.docslite` format.
    Redb,
}

/// Embedded document database: a Mongo-ish subset persisted to one file.
/// `.docslite` paths use the binary redb format; anything else is JSON.
/// JSON content inside a `.docslite` file is still read and upgraded on
/// the next save.
///
/// shortcut: whole-store rewrite per mutation — fine for small/local DBs,
/// upgrade to incremental redb writes if it outgrows this.
/// shortcut: no indexes — every find is a collection scan; add an index layer
/// when a query profile shows scans hurting.
pub struct Db {
    path: PathBuf,
    format: Format,
    collections: BTreeMap<String, Vec<Value>>,
}

/// Options for `find`: sort fields as (path, ascending), plus skip/limit.
#[derive(Default)]
pub struct FindOpts {
    pub sort: Vec<(String, bool)>,
    pub skip: usize,
    pub limit: Option<usize>,
}

impl Db {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref().to_path_buf();
        let is_docslite = path.extension().is_some_and(|e| e == "docslite");
        let (format, collections) = if is_docslite {
            match load_binary(&path) {
                // redb opened it, or the file is missing/empty -> binary mode
                Ok(Some(collections)) => (Format::Redb, collections),
                Ok(None) => (Format::Redb, BTreeMap::new()),
                // Not a redb file: try JSON, then upgrade on next save.
                Err(_) => {
                    let collections = load_json(&path)?;
                    (Format::Redb, collections)
                }
            }
        } else {
            (Format::Json, load_json(&path)?)
        };
        Ok(Self {
            path,
            format,
            collections,
        })
    }

    pub fn insert(&mut self, collection: &str, mut doc: Value) -> io::Result<String> {
        let obj = doc.as_object_mut().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "document must be an object")
        })?;
        let id = obj
            .get("_id")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(new_id);
        obj.insert("_id".into(), Value::String(id.clone()));
        self.collections
            .entry(collection.to_owned())
            .or_default()
            .push(doc);
        self.save()?;
        Ok(id)
    }

    /// Insert many documents; returns their `_id`s.
    pub fn insert_many(&mut self, collection: &str, docs: Vec<Value>) -> io::Result<Vec<String>> {
        let mut ids = Vec::with_capacity(docs.len());
        for doc in docs {
            ids.push(self.insert(collection, doc)?);
        }
        Ok(ids)
    }

    pub fn find(&self, collection: &str, filter: &Value) -> Vec<Value> {
        self.find_opts(collection, filter, &FindOpts::default())
    }

    pub fn find_opts(&self, collection: &str, filter: &Value, opts: &FindOpts) -> Vec<Value> {
        let mut out: Vec<Value> = self
            .collections
            .get(collection)
            .map(|docs| {
                docs.iter()
                    .filter(|doc| matches(doc, filter))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();

        if !opts.sort.is_empty() {
            let keys = opts.sort.clone();
            out.sort_by(|a, b| {
                for (path, asc) in &keys {
                    let ord = cmp_values(path_value(a, path), path_value(b, path));
                    let ord = if *asc { ord } else { ord.reverse() };
                    if ord != std::cmp::Ordering::Equal {
                        return ord;
                    }
                }
                std::cmp::Ordering::Equal
            });
        }
        let start = opts.skip.min(out.len());
        let end = opts
            .limit
            .map(|l| (start + l).min(out.len()))
            .unwrap_or(out.len());
        out[start..end.max(start)].to_vec()
    }

    /// Update the first document matching `filter` (updateOne); returns true if one matched.
    pub fn update(&mut self, collection: &str, filter: &Value, update: &Value) -> io::Result<bool> {
        self.update_inner(collection, filter, update, false)
            .map(|n| n > 0)
    }

    /// Update every document matching `filter` (updateMany); returns how many matched.
    pub fn update_many(
        &mut self,
        collection: &str,
        filter: &Value,
        update: &Value,
    ) -> io::Result<usize> {
        self.update_inner(collection, filter, update, true)
    }

    fn update_inner(
        &mut self,
        collection: &str,
        filter: &Value,
        update: &Value,
        all: bool,
    ) -> io::Result<usize> {
        let ops = update.as_object().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "update must be an object of operators",
            )
        })?;
        if ops.keys().any(|k| !k.starts_with('$')) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "update must use $-operators like {\"$set\": {...}}",
            ));
        }
        let Some(docs) = self.collections.get_mut(collection) else {
            return Ok(0);
        };
        let mut touched = 0;
        for doc in docs.iter_mut() {
            if !matches(doc, filter) {
                continue;
            }
            apply_update(doc, ops)?;
            touched += 1;
            if !all {
                break;
            }
        }
        if touched > 0 {
            self.save()?;
        }
        Ok(touched)
    }

    /// Remove all documents matching `filter` (deleteMany); returns how many were removed.
    pub fn remove(&mut self, collection: &str, filter: &Value) -> io::Result<usize> {
        let Some(docs) = self.collections.get_mut(collection) else {
            return Ok(0);
        };
        let before = docs.len();
        docs.retain(|doc| !matches(doc, filter));
        let removed = before - docs.len();
        if removed > 0 {
            self.save()?;
        }
        Ok(removed)
    }

    /// Remove the first document matching `filter`; returns true if one was removed.
    pub fn remove_one(&mut self, collection: &str, filter: &Value) -> io::Result<bool> {
        let Some(docs) = self.collections.get_mut(collection) else {
            return Ok(false);
        };
        let Some(pos) = docs.iter().position(|doc| matches(doc, filter)) else {
            return Ok(false);
        };
        docs.remove(pos);
        self.save()?;
        Ok(true)
    }

    /// Count documents matching `filter`.
    pub fn count(&self, collection: &str, filter: &Value) -> usize {
        self.collections
            .get(collection)
            .map(|docs| docs.iter().filter(|doc| matches(doc, filter)).count())
            .unwrap_or(0)
    }

    /// List collection names.
    pub fn collections(&self) -> Vec<&str> {
        self.collections.keys().map(String::as_str).collect()
    }

    /// Rewrite the file in the current format without changing data —
    /// also upgrades a JSON `.docslite` to the binary format.
    pub fn compact(&mut self) -> io::Result<()> {
        self.save()
    }

    fn save(&self) -> io::Result<()> {
        match self.format {
            Format::Json => {
                let json = serde_json::to_string_pretty(&self.collections)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                // Write-then-rename so a crash mid-save can't leave a truncated DB file.
                let tmp = self.path.with_extension("tmp");
                fs::write(&tmp, json)?;
                fs::rename(&tmp, &self.path)
            }
            Format::Redb => save_binary(&self.path, &self.collections),
        }
    }
}

fn load_json(path: &Path) -> io::Result<BTreeMap<String, Vec<Value>>> {
    match fs::read_to_string(path) {
        Ok(text) => {
            serde_json::from_str(&text).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(e) => Err(e),
    }
}

/// Open a `.docslite` file as redb. `Ok(None)` = missing/empty file.
fn load_binary(path: &Path) -> io::Result<Option<BTreeMap<String, Vec<Value>>>> {
    match fs::metadata(path) {
        Ok(m) if m.len() > 0 => {}
        Ok(_) => return Ok(None),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    }
    let db = redb::Database::open(path).map_err(io::Error::other)?;
    let rt = db.begin_read().map_err(io::Error::other)?;
    let table = rt.open_table(DOCS_TABLE).map_err(io::Error::other)?;
    let mut out: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    let mut current: Option<String> = None;
    for entry in table.iter().map_err(io::Error::other)? {
        let (key, value) = entry.map_err(io::Error::other)?;
        let (coll, _) = key.value().split_once('\u{1}').unwrap_or((key.value(), ""));
        if current.as_deref() != Some(coll) {
            out.entry(coll.to_owned()).or_default();
            current = Some(coll.to_owned());
        }
        let doc: Value = serde_json::from_str(value.value())
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        out.get_mut(coll)
            .expect("collection just inserted")
            .push(doc);
    }
    Ok(Some(out))
}

fn save_binary(path: &Path, collections: &BTreeMap<String, Vec<Value>>) -> io::Result<()> {
    // Write to a sibling temp file, then rename — same crash safety as JSON.
    let tmp = path.with_extension("tmp");
    let _ = fs::remove_file(&tmp);
    {
        let db = redb::Database::create(&tmp).map_err(io::Error::other)?;
        let tx = db.begin_write().map_err(io::Error::other)?;
        {
            let mut table = tx.open_table(DOCS_TABLE).map_err(io::Error::other)?;
            for (coll, docs) in collections {
                for (i, doc) in docs.iter().enumerate() {
                    let key = format!("{}\u{1}{:012}", coll, i);
                    let value = doc.to_string();
                    table
                        .insert(key.as_str(), value.as_str())
                        .map_err(io::Error::other)?;
                }
            }
        }
        tx.commit().map_err(io::Error::other)?;
    }
    fs::rename(&tmp, path)
}

// ---------- matching ----------

fn matches(doc: &Value, filter: &Value) -> bool {
    let Some(fields) = filter.as_object() else {
        return true;
    };
    fields.iter().all(|(key, want)| match key.as_str() {
        "$and" => want
            .as_array()
            .is_some_and(|fs| fs.iter().all(|f| matches(doc, f))),
        "$or" => want
            .as_array()
            .is_some_and(|fs| fs.iter().any(|f| matches(doc, f))),
        "$nor" => want
            .as_array()
            .is_some_and(|fs| fs.iter().all(|f| !matches(doc, f))),
        _ => field_matches(doc, key, want),
    })
}

fn field_matches(doc: &Value, path: &str, want: &Value) -> bool {
    let got = path_value(doc, path);
    match want.as_object() {
        // {field: {$gt: 5, $in: [...]}} — every operator must pass.
        Some(ops) if ops.keys().all(|k| k.starts_with('$')) => {
            ops.iter().all(|(op, arg)| op_matches(got, op, arg))
        }
        // {field: {a: 1}} nested equality via dot path is covered above;
        // a plain object literal means equality on the whole subdocument.
        _ => got.is_some_and(|g| g == want),
    }
}

fn op_matches(got: Option<&Value>, op: &str, arg: &Value) -> bool {
    use std::cmp::Ordering::*;
    match op {
        "$eq" => got.is_some_and(|g| g == arg),
        "$ne" => !got.is_some_and(|g| g == arg),
        "$gt" => got.is_some_and(|g| value_cmp(g, arg) == Greater),
        "$gte" => got.is_some_and(|g| value_cmp(g, arg) != Less),
        "$lt" => got.is_some_and(|g| value_cmp(g, arg) == Less),
        "$lte" => got.is_some_and(|g| value_cmp(g, arg) != Greater),
        "$in" => arg
            .as_array()
            .is_some_and(|arr| arr.iter().any(|v| got.is_some_and(|g| g == v))),
        "$nin" => arg
            .as_array()
            .is_some_and(|arr| !arr.iter().any(|v| got.is_some_and(|g| g == v))),
        "$exists" => got.is_some() == arg.as_bool().unwrap_or(false),
        "$regex" => {
            let (Some(g), Some(pat)) = (got.and_then(Value::as_str), arg.as_str()) else {
                return false;
            };
            Regex::new(pat).is_ok_and(|re| re.is_match(g))
        }
        _ => false,
    }
}

/// Resolve "a.b.0.c" against a document; numeric segments index arrays.
fn path_value<'a>(doc: &'a Value, path: &str) -> Option<&'a Value> {
    let mut cur = doc;
    for seg in path.split('.') {
        cur = match cur {
            Value::Object(map) => map.get(seg)?,
            Value::Array(arr) => arr.get(seg.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(cur)
}

fn cmp_values(a: Option<&Value>, b: Option<&Value>) -> std::cmp::Ordering {
    use std::cmp::Ordering::*;
    match (a, b) {
        (Some(x), Some(y)) => value_cmp(x, y),
        (Some(_), None) => Less, // missing sorts last ascending
        (None, Some(_)) => Greater,
        (None, None) => Equal,
    }
}

/// Total order over JSON values: numbers numerically, then by type rank,
/// strings/bools lexically, arrays/objects by serialized form.
fn value_cmp(a: &Value, b: &Value) -> std::cmp::Ordering {
    use std::cmp::Ordering::*;
    fn rank(v: &Value) -> u8 {
        match v {
            Value::Null => 0,
            Value::Bool(_) => 1,
            Value::Number(_) => 2,
            Value::String(_) => 3,
            Value::Array(_) => 4,
            Value::Object(_) => 5,
        }
    }
    if let (Some(x), Some(y)) = (a.as_f64(), b.as_f64()) {
        if rank(a) == 2 && rank(b) == 2 {
            return x.partial_cmp(&y).unwrap_or(Equal);
        }
    }
    match rank(a).cmp(&rank(b)) {
        Equal => match (a, b) {
            (Value::Bool(x), Value::Bool(y)) => x.cmp(y),
            (Value::String(x), Value::String(y)) => x.cmp(y),
            _ => a.to_string().cmp(&b.to_string()),
        },
        ord => ord,
    }
}

// ---------- updates ----------

fn apply_update(doc: &mut Value, ops: &Map<String, Value>) -> io::Result<()> {
    for (op, arg) in ops {
        let fields = arg.as_object().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{op} requires an object"),
            )
        })?;
        match op.as_str() {
            "$set" => {
                for (path, v) in fields {
                    set_path(doc, path, v.clone());
                }
            }
            "$unset" => {
                for path in fields.keys() {
                    unset_path(doc, path);
                }
            }
            "$inc" => {
                for (path, delta) in fields {
                    let cur = path_value(doc, path).and_then(Value::as_f64).unwrap_or(0.0);
                    let d = delta.as_f64().ok_or_else(|| {
                        io::Error::new(io::ErrorKind::InvalidInput, "$inc needs a number")
                    })?;
                    set_path(doc, path, json_num(cur + d));
                }
            }
            "$push" => {
                for (path, v) in fields {
                    let arr = ensure_array(doc, path);
                    arr.push(v.clone());
                }
            }
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("unsupported update operator {op}"),
                ));
            }
        }
    }
    Ok(())
}

fn json_num(f: f64) -> Value {
    if f.fract() == 0.0 && f.abs() < 9e15 {
        Value::from(f as i64)
    } else {
        serde_json::Number::from_f64(f).map_or(Value::Null, Value::Number)
    }
}

/// Walk `path`'s parent segments, creating objects where keys are missing.
/// Returns the parent container and the final segment. `None` for top-level
/// paths or when an array index is out of range.
fn ensure_parent<'a, 'p>(doc: &'a mut Value, path: &'p str) -> Option<(&'a mut Value, &'p str)> {
    let (parent, last) = path.rsplit_once('.')?;
    let mut cur = doc;
    for seg in parent.split('.') {
        if matches!(cur, Value::Null) {
            *cur = Value::Object(Map::new());
        }
        cur = match cur {
            Value::Object(map) => map.entry(seg.to_owned()).or_insert(Value::Null),
            Value::Array(arr) => arr.get_mut(seg.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some((cur, last))
}

fn set_path(doc: &mut Value, path: &str, v: Value) {
    if let Some((parent, last)) = ensure_parent(doc, path) {
        match parent {
            Value::Object(map) => {
                map.insert(last.to_owned(), v);
            }
            Value::Array(arr) => {
                if let Ok(i) = last.parse::<usize>() {
                    if i < arr.len() {
                        arr[i] = v;
                    }
                }
            }
            _ => {}
        }
    } else if let Value::Object(map) = doc {
        // Top-level key (no dot) or unresolvable path.
        map.insert(path.to_owned(), v);
    }
}

fn unset_path(doc: &mut Value, path: &str) {
    if let Some((parent, last)) = ensure_parent(doc, path) {
        match parent {
            Value::Object(map) => {
                map.remove(last);
            }
            Value::Array(arr) => {
                if let Ok(i) = last.parse::<usize>() {
                    if i < arr.len() {
                        arr.remove(i);
                    }
                }
            }
            _ => {}
        }
    } else if let Value::Object(map) = doc {
        map.remove(path);
    }
}

fn ensure_array<'a>(doc: &'a mut Value, path: &str) -> &'a mut Vec<Value> {
    let slot = if path.contains('.') {
        match ensure_parent(doc, path) {
            Some((Value::Object(map), last)) => map
                .entry(last.to_owned())
                .or_insert_with(|| Value::Array(vec![])),
            Some((Value::Array(arr), last)) => {
                let i = last
                    .parse::<usize>()
                    .expect("$push array index must be numeric");
                if i >= arr.len() {
                    panic!("$push array index out of range");
                }
                &mut arr[i]
            }
            Some(_) => panic!("$push parent is not an object"),
            None => panic!("$push path does not resolve"),
        }
    } else {
        match doc {
            Value::Object(map) => map
                .entry(path.to_owned())
                .or_insert_with(|| Value::Array(vec![])),
            _ => panic!("document is not an object"),
        }
    };
    slot.as_array_mut().expect("$push target is not an array")
}

// ---------- misc ----------

fn new_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{:x}{:x}", nanos, COUNTER.fetch_add(1, Ordering::Relaxed))
}

/// Parse a JSON document from a string; used by callers building docs by hand.
pub fn parse_doc(s: &str) -> io::Result<Value> {
    serde_json::from_str(s).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// Object construction helper so callers don't need serde derives.
pub fn obj(fields: &[(&str, Value)]) -> Value {
    Value::Object(
        fields
            .iter()
            .map(|(k, v)| ((*k).to_owned(), v.clone()))
            .collect::<Map<_, _>>(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn tmp_db() -> (Db, PathBuf) {
        let path = std::env::temp_dir().join(format!("docslite-test-{}", new_id()));
        (Db::open(&path).unwrap(), path)
    }

    #[test]
    fn crud_roundtrip() {
        let (mut db, path) = tmp_db();
        db.insert("users", obj(&[("name", json!("ann")), ("age", json!(30))]))
            .unwrap();
        db.insert("users", obj(&[("name", json!("bob")), ("age", json!(25))]))
            .unwrap();

        assert_eq!(db.count("users", &json!({})), 2);
        assert_eq!(db.find("users", &json!({"name": "ann"})).len(), 1);

        assert_eq!(
            db.update_many(
                "users",
                &json!({"age": {"$gte": 25}}),
                &json!({"$inc": {"age": 1}})
            )
            .unwrap(),
            2
        );
        assert_eq!(db.find("users", &json!({"age": 31})).len(), 1);

        assert!(db.remove_one("users", &json!({"name": "bob"})).unwrap());
        assert_eq!(db.count("users", &json!({})), 1);

        drop(db);
        let db = Db::open(&path).unwrap();
        assert_eq!(db.count("users", &json!({})), 1);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn query_operators_and_dot_paths() {
        let (mut db, path) = tmp_db();
        db.insert(
            "orders",
            json!({"customer": {"city": "HN"}, "items": [{"sku": "a", "qty": 2}], "total": 100}),
        )
        .unwrap();
        db.insert(
            "orders",
            json!({"customer": {"city": "SG"}, "items": [{"sku": "b", "qty": 5}], "total": 250}),
        )
        .unwrap();

        assert_eq!(db.count("orders", &json!({"customer.city": "HN"})), 1);
        assert_eq!(db.count("orders", &json!({"items.0.qty": {"$gt": 3}})), 1);
        assert_eq!(
            db.count(
                "orders",
                &json!({"$or": [{"total": {"$lt": 150}}, {"total": {"$gt": 200}}]})
            ),
            2
        );
        assert_eq!(db.count("orders", &json!({"total": {"$in": [100]}})), 1);
        assert_eq!(
            db.count("orders", &json!({"missing": {"$exists": false}})),
            2
        );
        assert_eq!(
            db.count("orders", &json!({"customer.city": {"$regex": "^H"}})),
            1
        );

        let sorted = db.find_opts(
            "orders",
            &json!({}),
            &FindOpts {
                sort: vec![("total".into(), false)],
                skip: 0,
                limit: Some(1),
            },
        );
        assert_eq!(sorted[0]["total"], 250);

        let _ = fs::remove_file(path);
    }

    #[test]
    fn update_operators() {
        let (mut db, path) = tmp_db();
        db.insert("docs", json!({"a": 1, "tags": ["x"], "nested": {"b": 2}}))
            .unwrap();
        db.update_many(
            "docs",
            &json!({}),
            &json!({"$set": {"nested.c": 3}, "$unset": {"a": ""}, "$push": {"tags": "y"}}),
        )
        .unwrap();
        let doc = &db.find("docs", &json!({}))[0];
        assert!(doc.get("a").is_none());
        assert_eq!(doc["nested"]["c"], 3);
        assert_eq!(doc["tags"], json!(["x", "y"]));

        let _ = fs::remove_file(path);
    }

    #[test]
    fn docslite_extension_uses_binary_format() {
        let path = std::env::temp_dir().join(format!("docslite-test-{}.docslite", new_id()));
        {
            let mut db = Db::open(&path).unwrap();
            db.insert("words", json!({"word": "hello", "n": 1}))
                .unwrap();
            db.insert("words", json!({"word": "world"})).unwrap();
        }
        // Binary file: not JSON text, and round-trips through redb.
        let head = fs::read(&path).unwrap();
        assert_ne!(head.first(), Some(&b'{'));
        let db = Db::open(&path).unwrap();
        assert_eq!(db.count("words", &json!({})), 2);
        assert_eq!(db.find("words", &json!({"word": "hello"}))[0]["n"], 1);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn json_docslite_upgrades_to_binary() {
        let path = std::env::temp_dir().join(format!("docslite-test-{}.docslite", new_id()));
        fs::write(&path, r#"{"words":[{"_id":"a","word":"hi"}]}"#).unwrap();
        let mut db = Db::open(&path).unwrap();
        assert_eq!(db.count("words", &json!({})), 1);
        db.insert("words", json!({"word": "yo"})).unwrap();
        let head = fs::read(&path).unwrap();
        assert_ne!(head.first(), Some(&b'{'));
        let db = Db::open(&path).unwrap();
        assert_eq!(db.count("words", &json!({})), 2);
        let _ = fs::remove_file(path);
    }
}
