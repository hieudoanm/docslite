mod convert;
mod schema;

pub use convert::{json_to_xml, xml_to_json, xml_to_json_with_options};
pub use schema::{generate_json_schema, validate_json_schema};

#[cfg(feature = "fs")]
use redb::{ReadableDatabase, ReadableTable};
use regex::RegexBuilder;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(not(target_arch = "wasm32"))]
use std::time::{SystemTime, UNIX_EPOCH};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// redb table: key = "<collection>\u{1}<idx:012>", value = document JSON.
#[cfg(feature = "fs")]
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
/// Redb saves are incremental: only collections touched since the last save
/// are rewritten, so insert/update cost does not scale with database size.
/// shortcut: no indexes — every find is a collection scan; add an index layer
/// when a query profile shows scans hurting.
/// shortcut: `remove`/`remove_one` rewrite the whole collection in redb
/// (indices shift); batch removals via `remove` pay it once.
pub struct Db {
    path: PathBuf,
    /// False for `Db::memory()` — mutations never touch disk.
    persist: bool,
    format: Format,
    collections: BTreeMap<String, Vec<Value>>,
    /// Collections whose documents changed since the last redb save.
    dirty: BTreeSet<String>,
    /// Collections deleted since the last redb save.
    dropped: BTreeSet<String>,
    /// Open redb handle for incremental writes (`None` until first binary save).
    #[cfg(feature = "fs")]
    redb: Option<redb::Database>,
    /// Advisory lock on `<file>.lock`, held for the Db's lifetime so a second
    /// process cannot open the same database concurrently.
    _lock: Option<File>,
}

/// Options for `find`: sort fields as (path, ascending), plus skip/limit and
/// an optional Mongo-style projection (`{"a": 1}` include / `{"a": 0}` exclude).
#[derive(Default)]
pub struct FindOpts {
    pub sort: Vec<(String, bool)>,
    pub skip: usize,
    pub limit: Option<usize>,
    pub projection: Option<Value>,
}

impl Db {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref().to_path_buf();
        #[cfg(feature = "fs")]
        let lock = Some(acquire_lock(&path)?);
        #[cfg(not(feature = "fs"))]
        let lock = None;
        #[cfg(feature = "fs")]
        let is_docslite = path.extension().is_some_and(|e| e == "docslite");
        #[cfg(feature = "fs")]
        let (format, collections, redb) = if is_docslite {
            match open_redb(&path) {
                // redb opened it -> binary mode with a live handle for
                // incremental writes.
                Ok(Some((collections, db))) => (Format::Redb, collections, Some(db)),
                // Missing/empty file -> binary mode, handle opens on first save.
                Ok(None) => (Format::Redb, BTreeMap::new(), None),
                // Not a redb file: try JSON, then upgrade on next save.
                Err(_) => (Format::Redb, load_json(&path)?, None),
            }
        } else {
            (Format::Json, load_json(&path)?, None)
        };
        #[cfg(not(feature = "fs"))]
        let (format, collections) = (Format::Json, load_json(&path)?);
        Ok(Self {
            path,
            persist: true,
            format,
            collections,
            dirty: BTreeSet::new(),
            dropped: BTreeSet::new(),
            #[cfg(feature = "fs")]
            redb,
            _lock: lock,
        })
    }

    /// In-memory database — nothing is persisted. Used by the wasm bindings.
    pub fn memory() -> Self {
        Self {
            path: PathBuf::from(":memory:"),
            persist: false,
            format: Format::Json,
            collections: BTreeMap::new(),
            dirty: BTreeSet::new(),
            dropped: BTreeSet::new(),
            #[cfg(feature = "fs")]
            redb: None,
            _lock: None,
        }
    }

    /// Insert one document; returns its `_id`. Rejects duplicate `_id`s.
    pub fn insert(&mut self, collection: &str, doc: Value) -> io::Result<String> {
        let (doc, id) = prepare_doc(doc)?;
        self.check_dup_id(collection, &id)?;
        self.collections
            .entry(collection.to_owned())
            .or_default()
            .push(doc);
        self.dirty.insert(collection.to_owned());
        self.save()?;
        Ok(id)
    }

    /// Insert many documents in one save; returns their `_id`s.
    pub fn insert_many(&mut self, collection: &str, docs: Vec<Value>) -> io::Result<Vec<String>> {
        let entry = self.collections.entry(collection.to_owned()).or_default();
        let mut ids = Vec::with_capacity(docs.len());
        for doc in docs {
            let (doc, id) = prepare_doc(doc)?;
            check_dup_id_in(entry, &id)?;
            entry.push(doc);
            ids.push(id);
        }
        self.dirty.insert(collection.to_owned());
        self.save()?;
        Ok(ids)
    }

    fn check_dup_id(&self, collection: &str, id: &str) -> io::Result<()> {
        if let Some(docs) = self.collections.get(collection) {
            check_dup_id_in(docs, id)?;
        }
        Ok(())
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
        let page = &out[start..end.max(start)];
        match &opts.projection {
            Some(spec) => page.iter().map(|d| project(d, spec)).collect(),
            None => page.to_vec(),
        }
    }

    /// First document matching `filter`, or `None`.
    pub fn find_one(&self, collection: &str, filter: &Value) -> Option<Value> {
        self.collections
            .get(collection)?
            .iter()
            .find(|doc| matches(doc, filter))
            .cloned()
    }

    /// Sorted unique values of `field` (dot-paths allowed) across the collection.
    pub fn distinct(&self, collection: &str, field: &str) -> Vec<Value> {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        if let Some(docs) = self.collections.get(collection) {
            for doc in docs {
                if let Some(v) = path_value(doc, field) {
                    if seen.insert(v.to_string()) {
                        out.push(v.clone());
                    }
                }
            }
        }
        out.sort_by(value_cmp);
        out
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

    /// Update the first match, or insert a document built from the filter's
    /// equality fields plus the update operators when nothing matches.
    /// Returns the new `_id` on insert, `None` on update.
    pub fn upsert(
        &mut self,
        collection: &str,
        filter: &Value,
        update: &Value,
    ) -> io::Result<Option<String>> {
        if self.update_inner(collection, filter, update, false)? > 0 {
            return Ok(None);
        }
        let doc = upsert_doc(filter, update)?;
        self.insert(collection, doc).map(Some)
    }

    /// Replace the first document matching `filter` wholesale. The `_id` is
    /// preserved: a different `_id` in `doc` is an error, a missing one is
    /// filled in from the replaced document.
    pub fn replace_one(
        &mut self,
        collection: &str,
        filter: &Value,
        mut doc: Value,
    ) -> io::Result<bool> {
        let Some(docs) = self.collections.get_mut(collection) else {
            return Ok(false);
        };
        let Some(pos) = docs.iter().position(|d| matches(d, filter)) else {
            return Ok(false);
        };
        let old_id = docs[pos].get("_id").cloned();
        match (old_id, doc.get("_id").cloned()) {
            (Some(old), Some(new)) if old != new => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "replacement _id does not match the replaced document",
                ));
            }
            (Some(old), None) => {
                doc.as_object_mut()
                    .expect("document must be an object")
                    .insert("_id".into(), old);
            }
            (None, None) => {
                let id = new_id();
                doc.as_object_mut()
                    .expect("document must be an object")
                    .insert("_id".into(), Value::String(id));
            }
            _ => {}
        }
        docs[pos] = doc;
        self.dirty.insert(collection.to_owned());
        self.save()?;
        Ok(true)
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
            apply_update(doc, ops, false)?;
            touched += 1;
            if !all {
                break;
            }
        }
        if touched > 0 {
            self.dirty.insert(collection.to_owned());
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
            self.dirty.insert(collection.to_owned());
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
        self.dirty.insert(collection.to_owned());
        self.save()?;
        Ok(true)
    }

    /// Drop a whole collection; returns true if it existed.
    pub fn drop_collection(&mut self, collection: &str) -> io::Result<bool> {
        if self.collections.remove(collection).is_none() {
            return Ok(false);
        }
        self.dirty.remove(collection);
        self.dropped.insert(collection.to_owned());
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

    /// Export the whole database as a `{"collection": [doc, ...]}` object.
    pub fn export(&self) -> Value {
        Value::Object(
            self.collections
                .iter()
                .map(|(k, v)| (k.clone(), Value::Array(v.clone())))
                .collect(),
        )
    }

    /// Import a docslite JSON export, merging by `_id` (existing docs are
    /// replaced, new ones inserted). Returns the number of documents written.
    pub fn import(&mut self, data: &Value) -> io::Result<usize> {
        let obj = data.as_object().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "import expects {\"coll\": [docs]}",
            )
        })?;
        let mut n = 0;
        for (collection, docs) in obj {
            let arr = docs.as_array().ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("collection {collection:?} must map to an array"),
                )
            })?;
            let entry = self.collections.entry(collection.clone()).or_default();
            for doc in arr {
                let mut doc = doc.clone();
                if doc.as_object().is_none() {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "documents must be objects",
                    ));
                }
                let id = doc.get("_id").and_then(Value::as_str).map(str::to_owned);
                match id.and_then(|id| {
                    entry
                        .iter()
                        .position(|d| d.get("_id").and_then(Value::as_str) == Some(id.as_str()))
                        .map(|pos| (pos, id))
                }) {
                    Some((pos, _)) => entry[pos] = doc,
                    None => {
                        if doc.get("_id").and_then(Value::as_str).is_none() {
                            let new = new_id();
                            doc.as_object_mut()
                                .expect("checked above")
                                .insert("_id".into(), Value::String(new));
                        }
                        entry.push(doc);
                    }
                }
                n += 1;
            }
            self.dirty.insert(collection.clone());
        }
        self.save()?;
        Ok(n)
    }

    /// Rewrite the file in the current format without changing data —
    /// also upgrades a JSON `.docslite` to the binary format.
    pub fn compact(&mut self) -> io::Result<()> {
        if self.format == Format::Redb {
            self.dirty = self.collections.keys().cloned().collect();
            self.dropped.clear();
        }
        self.save()
    }

    fn save(&mut self) -> io::Result<()> {
        if !self.persist {
            self.dirty.clear();
            self.dropped.clear();
            return Ok(());
        }
        match self.format {
            Format::Json => {
                let json = serde_json::to_string_pretty(&self.collections)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                // Write-then-rename so a crash mid-save can't leave a truncated DB file.
                let tmp = self.path.with_extension("tmp");
                fs::write(&tmp, json)?;
                fs::rename(&tmp, &self.path)?;
                self.dirty.clear();
                self.dropped.clear();
                Ok(())
            }
            Format::Redb => self.save_redb(),
        }
    }

    #[cfg(feature = "fs")]
    fn save_redb(&mut self) -> io::Result<()> {
        // No live handle yet (fresh file or JSON upgrade): full build via
        // temp file + rename, then keep the handle for incremental writes.
        if self.redb.is_none() {
            save_binary(&self.path, &self.collections)?;
            self.redb = Some(redb::Database::open(&self.path).map_err(io::Error::other)?);
            self.dirty.clear();
            self.dropped.clear();
            return Ok(());
        }
        if self.dirty.is_empty() && self.dropped.is_empty() {
            return Ok(());
        }
        let db = self.redb.as_ref().expect("checked above");
        let tx = db.begin_write().map_err(io::Error::other)?;
        {
            let mut table = tx.open_table(DOCS_TABLE).map_err(io::Error::other)?;
            for coll in self.dropped.iter() {
                let prefix = collection_prefix(coll);
                table
                    .retain(|k, _| !k.starts_with(prefix.as_str()))
                    .map_err(io::Error::other)?;
            }
            for coll in self.dirty.iter() {
                if self.dropped.contains(coll) {
                    continue;
                }
                let prefix = collection_prefix(coll);
                table
                    .retain(|k, _| !k.starts_with(prefix.as_str()))
                    .map_err(io::Error::other)?;
                if let Some(docs) = self.collections.get(coll) {
                    for (i, doc) in docs.iter().enumerate() {
                        let key = format!("{}{}{:012}", coll, '\u{1}', i);
                        let value = doc.to_string();
                        table
                            .insert(key.as_str(), value.as_str())
                            .map_err(io::Error::other)?;
                    }
                }
            }
        }
        tx.commit().map_err(io::Error::other)?;
        self.dirty.clear();
        self.dropped.clear();
        Ok(())
    }

    #[cfg(not(feature = "fs"))]
    fn save_redb(&mut self) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "redb support not compiled in (feature `fs` disabled)",
        ))
    }
}

#[cfg(feature = "fs")]
fn collection_prefix(coll: &str) -> String {
    format!("{coll}\u{1}")
}

fn check_dup_id_in(docs: &[Value], id: &str) -> io::Result<()> {
    if docs
        .iter()
        .any(|d| d.get("_id").and_then(Value::as_str) == Some(id))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("duplicate _id {id:?}"),
        ));
    }
    Ok(())
}

/// Advisory lock so two processes cannot open the same DB file at once.
/// The lock lives on `<filename>.lock` and is released when the Db drops
/// (or the process exits — flock semantics).
#[cfg(feature = "fs")]
fn acquire_lock(path: &Path) -> io::Result<File> {
    let mut name = path.as_os_str().to_os_string();
    name.push(".lock");
    let lock_path = PathBuf::from(name);
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)?;
    file.try_lock().map_err(|_| {
        io::Error::new(
            io::ErrorKind::WouldBlock,
            format!(
                "database is locked by another docslite process ({})",
                lock_path.display()
            ),
        )
    })?;
    Ok(file)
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

/// Open a `.docslite` file as redb, keeping the handle for incremental
/// writes. `Ok(None)` = missing/empty file; `Err` = not a redb file (JSON).
#[cfg(feature = "fs")]
type OpenedRedb = (BTreeMap<String, Vec<Value>>, redb::Database);

#[cfg(feature = "fs")]
fn open_redb(path: &Path) -> io::Result<Option<OpenedRedb>> {
    match fs::metadata(path) {
        Ok(m) if m.len() > 0 => {}
        Ok(_) => return Ok(None),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    }
    let db = redb::Database::open(path).map_err(io::Error::other)?;
    let collections = read_redb(&db)?;
    Ok(Some((collections, db)))
}

#[cfg(feature = "fs")]
fn read_redb(db: &redb::Database) -> io::Result<BTreeMap<String, Vec<Value>>> {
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
    Ok(out)
}

/// Full rebuild of the redb file via temp file + rename (first save after
/// open, JSON upgrade, or anything the incremental path can't express).
#[cfg(feature = "fs")]
fn save_binary(path: &Path, collections: &BTreeMap<String, Vec<Value>>) -> io::Result<()> {
    let tmp = path.with_extension("tmp");
    let _ = fs::remove_file(&tmp);
    {
        let db = redb::Database::create(&tmp).map_err(io::Error::other)?;
        let tx = db.begin_write().map_err(io::Error::other)?;
        {
            let mut table = tx.open_table(DOCS_TABLE).map_err(io::Error::other)?;
            for (coll, docs) in collections {
                for (i, doc) in docs.iter().enumerate() {
                    let key = format!("{}{}{:012}", coll, '\u{1}', i);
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
        "$expr" => eval_expr(doc, want),
        _ => field_matches(doc, key, want),
    })
}

fn field_matches(doc: &Value, path: &str, want: &Value) -> bool {
    let got = path_value(doc, path);
    match want.as_object() {
        // {field: {$gt: 5, $in: [...]}} — every operator must pass.
        Some(ops) if ops.keys().all(|k| k.starts_with('$')) => {
            // $options is a modifier for a sibling $regex, not a matcher itself.
            let options = ops.get("$options").and_then(Value::as_str).unwrap_or("");
            ops.iter().all(|(op, arg)| match op.as_str() {
                "$options" => true,
                "$regex" => regex_matches(got, arg, options),
                _ => op_matches(got, op, arg),
            })
        }
        // A plain object literal means equality on the whole subdocument.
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
        "$regex" => regex_matches(got, arg, ""),
        "$size" => got
            .and_then(Value::as_array)
            .is_some_and(|a| arg.as_u64() == Some(a.len() as u64)),
        "$all" => match (got.and_then(Value::as_array), arg.as_array()) {
            (Some(have), Some(want)) => want.iter().all(|v| have.contains(v)),
            _ => false,
        },
        "$elemMatch" => match (got.and_then(Value::as_array), arg.as_object()) {
            (Some(arr), Some(ops)) if ops.keys().all(|k| k.starts_with('$')) => arr
                .iter()
                .any(|el| ops.iter().all(|(op, a)| op_matches(Some(el), op, a))),
            (Some(arr), _) => arr.iter().any(|el| matches(el, arg)),
            _ => false,
        },
        "$type" => type_matches(got, arg.as_str().unwrap_or("")),
        _ => false,
    }
}

fn regex_matches(got: Option<&Value>, arg: &Value, options: &str) -> bool {
    let (Some(g), Some(pat)) = (got.and_then(Value::as_str), arg.as_str()) else {
        return false;
    };
    let mut builder = RegexBuilder::new(pat);
    builder
        .case_insensitive(options.contains('i'))
        .multi_line(options.contains('m'))
        .dot_matches_new_line(options.contains('s'))
        .ignore_whitespace(options.contains('x'));
    builder.build().is_ok_and(|re| re.is_match(g))
}

fn type_matches(got: Option<&Value>, name: &str) -> bool {
    let Some(v) = got else {
        return name == "missing";
    };
    match name {
        "string" => v.is_string(),
        "number" => v.is_number(),
        "int" => v.as_i64().is_some() || v.as_u64().is_some(),
        "double" => v.as_f64().is_some() && v.as_i64().is_none() && v.as_u64().is_none(),
        "bool" | "boolean" => v.is_boolean(),
        "object" => v.is_object(),
        "array" => v.is_array(),
        "null" => v.is_null(),
        "missing" => false,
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

// ---------- $expr ----------

/// Minimal aggregation-expression evaluator for `$expr` filters:
/// `{"$eq": [a, b]}`, `$ne/$gt/$gte/$lt/$lte`, `$and/$or/$not`.
/// Operands are literals or `"$path"` field references.
fn eval_expr(doc: &Value, expr: &Value) -> bool {
    let Some(obj) = expr.as_object() else {
        return false;
    };
    obj.iter().all(|(op, arg)| expr_op(doc, op, arg))
}

fn expr_op(doc: &Value, op: &str, arg: &Value) -> bool {
    match op {
        "$and" => arg
            .as_array()
            .is_some_and(|a| a.iter().all(|e| eval_expr(doc, e))),
        "$or" => arg
            .as_array()
            .is_some_and(|a| a.iter().any(|e| eval_expr(doc, e))),
        "$not" => !eval_expr(doc, arg),
        "$eq" | "$ne" | "$gt" | "$gte" | "$lt" | "$lte" => {
            let Some(pair) = arg.as_array().filter(|a| a.len() == 2) else {
                return false;
            };
            let l = expr_operand(doc, &pair[0]);
            let r = expr_operand(doc, &pair[1]);
            match op {
                "$eq" => l == r,
                "$ne" => l != r,
                _ => {
                    let ord = cmp_values(l.as_ref(), r.as_ref());
                    match op {
                        "$gt" => ord == std::cmp::Ordering::Greater,
                        "$gte" => ord != std::cmp::Ordering::Less,
                        "$lt" => ord == std::cmp::Ordering::Less,
                        _ => ord != std::cmp::Ordering::Greater, // $lte
                    }
                }
            }
        }
        _ => false,
    }
}

fn expr_operand(doc: &Value, v: &Value) -> Option<Value> {
    if let Some(s) = v.as_str() {
        if let Some(path) = s.strip_prefix('$') {
            return path_value(doc, path).cloned();
        }
    }
    Some(v.clone())
}

// ---------- updates ----------

fn apply_update(doc: &mut Value, ops: &Map<String, Value>, for_insert: bool) -> io::Result<()> {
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
            // Only applies to documents created by an upsert insert.
            "$setOnInsert" => {
                if for_insert {
                    for (path, v) in fields {
                        set_path(doc, path, v.clone());
                    }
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
            "$mul" => {
                for (path, factor) in fields {
                    let f = factor.as_f64().ok_or_else(|| {
                        io::Error::new(io::ErrorKind::InvalidInput, "$mul needs a number")
                    })?;
                    let Some(cur) = path_value(doc, path) else {
                        continue; // missing field stays missing
                    };
                    let cur = cur.as_f64().ok_or_else(|| {
                        io::Error::new(
                            io::ErrorKind::InvalidInput,
                            format!("$mul on non-numeric field {path:?}"),
                        )
                    })?;
                    set_path(doc, path, json_num(cur * f));
                }
            }
            "$push" => {
                for (path, v) in fields {
                    let arr = ensure_array(doc, path);
                    arr.push(v.clone());
                }
            }
            "$addToSet" => {
                for (path, v) in fields {
                    let arr = ensure_array(doc, path);
                    if !arr.contains(v) {
                        arr.push(v.clone());
                    }
                }
            }
            "$pull" => {
                for (path, cond) in fields {
                    pull_path(doc, path, cond);
                }
            }
            "$rename" => {
                for (path, new_name) in fields {
                    let new_name = new_name.as_str().ok_or_else(|| {
                        io::Error::new(io::ErrorKind::InvalidInput, "$rename needs a string")
                    })?;
                    rename_path(doc, path, new_name)?;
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

/// Build the document an upsert inserts: equality fields from the filter
/// (top-level, non-operator values only) with the update operators applied.
fn upsert_doc(filter: &Value, update: &Value) -> io::Result<Value> {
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
    let mut doc = Value::Object(Map::new());
    if let Some(fields) = filter.as_object() {
        for (key, want) in fields {
            if key.starts_with('$') || is_operator_obj(want) {
                continue;
            }
            set_path(&mut doc, key, want.clone());
        }
    }
    apply_update(&mut doc, ops, true)?;
    Ok(doc)
}

fn is_operator_obj(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| !o.is_empty() && o.keys().all(|k| k.starts_with('$')))
}

fn pull_path(doc: &mut Value, path: &str, cond: &Value) {
    let Some(arr) = array_slot(doc, path) else {
        return;
    };
    arr.retain(|el| !pull_match(el, cond));
}

/// `$pull` condition: a query object (`{"$gt": 5}`) matches element-wise;
/// anything else is plain equality.
fn pull_match(el: &Value, cond: &Value) -> bool {
    match cond.as_object() {
        Some(ops) if ops.keys().all(|k| k.starts_with('$')) => {
            ops.iter().all(|(op, arg)| op_matches(Some(el), op, arg))
        }
        _ => el == cond,
    }
}

fn rename_path(doc: &mut Value, from: &str, to: &str) -> io::Result<()> {
    if from == to {
        return Ok(());
    }
    let Some(v) = path_value(doc, from).cloned() else {
        return Ok(()); // missing source: no-op
    };
    if path_value(doc, to).is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("$rename target {to:?} already exists"),
        ));
    }
    unset_path(doc, from);
    set_path(doc, to, v);
    Ok(())
}

fn json_num(f: f64) -> Value {
    if f.fract() == 0.0 && f.abs() < 9e15 {
        Value::from(f as i64)
    } else {
        serde_json::Number::from_f64(f).map_or(Value::Null, Value::Number)
    }
}

/// Validate + normalize a document for insert: must be an object, gets an
/// `_id` (kept if a string is present, generated otherwise).
fn prepare_doc(mut doc: Value) -> io::Result<(Value, String)> {
    let obj = doc
        .as_object_mut()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "document must be an object"))?;
    let id = obj
        .get("_id")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(new_id);
    obj.insert("_id".into(), Value::String(id.clone()));
    Ok((doc, id))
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
            // Missing intermediate object — create it, then write.
            Value::Null => {
                *parent = Value::Object(Map::new());
                if let Value::Object(map) = parent {
                    map.insert(last.to_owned(), v);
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

/// Mutable access to the array at `path` without creating anything.
fn array_slot<'a>(doc: &'a mut Value, path: &str) -> Option<&'a mut Vec<Value>> {
    if !path.contains('.') {
        return match doc {
            Value::Object(map) => map.get_mut(path)?.as_array_mut(),
            _ => None,
        };
    }
    let (parent, last) = path.rsplit_once('.')?;
    let mut cur = doc;
    for seg in parent.split('.') {
        cur = match cur {
            Value::Object(map) => map.get_mut(seg)?,
            Value::Array(arr) => arr.get_mut(seg.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    match cur {
        Value::Object(map) => map.get_mut(last)?.as_array_mut(),
        Value::Array(arr) => arr.get_mut(last.parse::<usize>().ok()?)?.as_array_mut(),
        _ => None,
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

// ---------- projection ----------

/// Mongo-style projection: `{"a": 1, "b.c": 1}` keeps only those paths
/// (`_id` kept unless `"_id": 0`); all-falsy specs exclude instead.
/// Dotted include paths resolve through objects only — array-element
/// projections are skipped.
fn project(doc: &Value, spec: &Value) -> Value {
    let Some(fields) = spec.as_object() else {
        return doc.clone();
    };
    fn truthy(v: &Value) -> bool {
        v == &Value::Bool(true) || v.as_i64() == Some(1) || v.as_f64() == Some(1.0)
    }
    let include_mode = fields
        .iter()
        .find(|(k, _)| k.as_str() != "_id")
        .map(|(_, v)| truthy(v));
    match include_mode {
        Some(true) => {
            let mut out = Value::Object(Map::new());
            let keep_id = fields.get("_id").is_none_or(truthy);
            if keep_id {
                if let Some(id) = doc.get("_id") {
                    out.as_object_mut()
                        .expect("object")
                        .insert("_id".into(), id.clone());
                }
            }
            for (path, v) in fields {
                if path == "_id" || !truthy(v) {
                    continue;
                }
                if let Some(val) = path_value(doc, path) {
                    set_path(&mut out, path, val.clone());
                }
            }
            out
        }
        _ => {
            let mut out = doc.clone();
            for (path, v) in fields {
                if !truthy(v) {
                    unset_path(&mut out, path);
                }
            }
            out
        }
    }
}

// ---------- misc ----------

fn new_id() -> String {
    let nanos = now_nanos();
    format!("{:x}{:x}", nanos, COUNTER.fetch_add(1, Ordering::Relaxed))
}

#[cfg(not(target_arch = "wasm32"))]
fn now_nanos() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

// SystemTime is unsupported on wasm32-unknown-unknown; js-sys Date works.
#[cfg(target_arch = "wasm32")]
fn now_nanos() -> u128 {
    (js_sys::Date::now() * 1e6) as u128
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
        let _ = fs::remove_file(format!("{}.lock", path.display()));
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
                projection: None,
            },
        );
        assert_eq!(sorted[0]["total"], 250);

        let _ = fs::remove_file(format!("{}.lock", path.display()));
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

        let _ = fs::remove_file(format!("{}.lock", path.display()));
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
        drop(db);
        let _ = fs::remove_file(format!("{}.lock", path.display()));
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
        drop(db);
        let db = Db::open(&path).unwrap();
        assert_eq!(db.count("words", &json!({})), 2);
        drop(db);
        let _ = fs::remove_file(format!("{}.lock", path.display()));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn duplicate_id_rejected() {
        let (mut db, path) = tmp_db();
        db.insert("users", json!({"_id": "u1", "name": "a"}))
            .unwrap();
        let err = db
            .insert("users", json!({"_id": "u1", "name": "b"}))
            .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
        // Same _id in a different collection is fine.
        db.insert("orders", json!({"_id": "u1"})).unwrap();
        let _ = fs::remove_file(format!("{}.lock", path.display()));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn new_query_operators() {
        let (mut db, path) = tmp_db();
        db.insert("t", json!({"tags": ["a", "b"], "n": 5})).unwrap();
        db.insert("t", json!({"tags": ["c"], "n": 10})).unwrap();

        assert_eq!(db.count("t", &json!({"tags": {"$size": 2}})), 1);
        assert_eq!(db.count("t", &json!({"tags": {"$all": ["a", "b"]}})), 1);
        assert_eq!(
            db.count("t", &json!({"tags": {"$elemMatch": {"$regex": "^[ab]$"}}})),
            1
        );
        assert_eq!(db.count("t", &json!({"n": {"$type": "int"}})), 2);
        assert_eq!(db.count("t", &json!({"n": {"$type": "string"}})), 0);
        assert_eq!(db.count("t", &json!({"$expr": {"$gt": ["$n", 7]}})), 1);
        assert_eq!(
            db.count(
                "t",
                &json!({"$expr": {"$and": [{"$gte": ["$n", 5]}, {"$lt": ["$n", 10]}]}})
            ),
            1
        );

        let _ = fs::remove_file(format!("{}.lock", path.display()));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn regex_options_and_projection() {
        let (mut db, path) = tmp_db();
        db.insert("t", json!({"name": "Hello", "secret": 1, "keep": {"x": 1}}))
            .unwrap();
        assert_eq!(
            db.count(
                "t",
                &json!({"name": {"$regex": "^hello$", "$options": "i"}})
            ),
            1
        );

        let projected = db.find_opts(
            "t",
            &json!({}),
            &FindOpts {
                sort: vec![],
                skip: 0,
                limit: None,
                projection: Some(json!({"keep": 1, "secret": 0})),
            },
        );
        // First non-_id field decides the mode -> include: only "keep" survives.
        assert!(projected[0].get("name").is_none());
        assert!(projected[0].get("keep").is_some());
        let inc = db.find_opts(
            "t",
            &json!({}),
            &FindOpts {
                sort: vec![],
                skip: 0,
                limit: None,
                projection: Some(json!({"keep.x": 1})),
            },
        );
        assert_eq!(inc[0], json!({"_id": inc[0]["_id"], "keep": {"x": 1}}));

        let _ = fs::remove_file(format!("{}.lock", path.display()));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn new_update_operators() {
        let (mut db, path) = tmp_db();
        db.insert(
            "t",
            json!({"scores": [1, 5, 9], "tags": ["a", "b"], "old": 1, "price": 10}),
        )
        .unwrap();
        db.update_many(
            "t",
            &json!({}),
            &json!({
                "$pull": {"scores": {"$gt": 4}},
                "$addToSet": {"tags": "a"},
                "$mul": {"price": 2},
                "$rename": {"old": "renamed"},
            }),
        )
        .unwrap();
        let doc = &db.find("t", &json!({}))[0];
        assert_eq!(doc["scores"], json!([1]));
        assert_eq!(doc["tags"], json!(["a", "b"])); // "a" not duplicated
        assert_eq!(doc["price"], 20);
        assert_eq!(doc["renamed"], 1);
        assert!(doc.get("old").is_none());

        // $pull by equality, $rename onto an existing field errors
        db.update_many("t", &json!({}), &json!({"$pull": {"tags": "b"}}))
            .unwrap();
        assert_eq!(db.find("t", &json!({}))[0]["tags"], json!(["a"]));
        assert!(
            db.update_many("t", &json!({}), &json!({"$rename": {"renamed": "price"}}))
                .is_err()
        );

        let _ = fs::remove_file(format!("{}.lock", path.display()));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn find_one_distinct_drop_replace_upsert_export_import() {
        let (mut db, path) = tmp_db();
        db.insert("u", json!({"name": "a", "city": "HN"})).unwrap();
        db.insert("u", json!({"name": "b", "city": "SG"})).unwrap();
        db.insert("u", json!({"name": "c", "city": "HN"})).unwrap();

        assert_eq!(
            db.find_one("u", &json!({"city": "HN"})).unwrap()["name"],
            "a"
        );
        assert_eq!(db.distinct("u", "city"), vec![json!("HN"), json!("SG")]);

        // upsert: no match -> insert built from filter equality + $set
        let id = db
            .upsert(
                "u",
                &json!({"city": "HN", "name": "d"}),
                &json!({"$set": {"x": 1}}),
            )
            .unwrap();
        assert!(id.is_some());
        assert_eq!(
            db.count("u", &json!({"name": "d", "x": 1, "city": "HN"})),
            1
        );
        // upsert: match -> update, returns None
        assert!(
            db.upsert("u", &json!({"name": "d"}), &json!({"$set": {"x": 2}}))
                .unwrap()
                .is_none()
        );
        assert_eq!(db.find_one("u", &json!({"name": "d"})).unwrap()["x"], 2);

        // replace_one preserves _id
        let target = db.find_one("u", &json!({"name": "a"})).unwrap();
        let old_id = target["_id"].clone();
        assert!(
            db.replace_one("u", &json!({"name": "a"}), json!({"name": "z"}))
                .unwrap()
        );
        let rep = db.find_one("u", &json!({"name": "z"})).unwrap();
        assert_eq!(rep["_id"], old_id);

        // export/import round-trip merges by _id
        let exported = db.export();
        let mut db2 = Db::memory();
        assert_eq!(db2.import(&exported).unwrap(), 4);
        assert_eq!(db2.count("u", &json!({})), 4);

        assert!(db.drop_collection("u").unwrap());
        assert!(!db.drop_collection("u").unwrap());
        assert_eq!(db.collections(), Vec::<&str>::new());

        let _ = fs::remove_file(format!("{}.lock", path.display()));
        let _ = fs::remove_file(path);
    }
}
