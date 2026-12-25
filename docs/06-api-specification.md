# 06 — API specification

## Rust API (`docslite-core`, lib name `docslite`)

```rust
pub struct Db { /* … */ }
pub struct FindOpts { pub sort: Vec<(String, bool)>, pub skip: usize, pub limit: Option<usize> }

impl Db {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Db>;
    pub fn insert(&mut self, collection: &str, doc: Value) -> io::Result<String>;
    pub fn insert_many(&mut self, collection: &str, docs: Vec<Value>) -> io::Result<Vec<String>>;
    pub fn find(&self, collection: &str, filter: &Value) -> Vec<Value>;
    pub fn find_opts(&self, collection: &str, filter: &Value, opts: &FindOpts) -> Vec<Value>;
    pub fn update(&mut self, collection: &str, filter: &Value, update: &Value) -> io::Result<bool>;
    pub fn update_many(&mut self, collection: &str, filter: &Value, update: &Value) -> io::Result<usize>;
    pub fn remove(&mut self, collection: &str, filter: &Value) -> io::Result<usize>;
    pub fn remove_one(&mut self, collection: &str, filter: &Value) -> io::Result<bool>;
    pub fn count(&self, collection: &str, filter: &Value) -> usize;
    pub fn collections(&self) -> Vec<&str>;
}

pub fn parse_doc(s: &str) -> io::Result<Value>;
pub fn obj(fields: &[(&str, Value)]) -> Value;
pub fn json_to_xml(value: &Value, root_name: &str) -> io::Result<String>;
pub fn xml_to_json(xml: &str) -> io::Result<Value>;
pub fn xml_to_json_with_options(xml: &str, infer_scalars: bool) -> io::Result<Value>;
pub fn generate_json_schema(value: &Value) -> Value;
pub fn validate_json_schema(schema: &Value, instance: &Value) -> io::Result<Value>;
```

Error contract: `io::Error` with `InvalidInput` for malformed documents, update
operators or non-numeric `$inc` deltas; `InvalidData` for an unparseable db
file.

## CLI contract

```
docslite [--db <file>] <command>

insert       <collection> <doc-json>          → _id on stdout
find         <collection> [filter-json]       → JSON array on stdout
update       <collection> <filter> <update>   → 1|0
update-many  <collection> <filter> <update>   → count
remove       <collection> [filter-json]       → count
count        <collection> [filter-json]       → count
json-to-xml  <input> [--root name] [-o out]   → XML (no --db)
xml-to-json  <input> [--no-infer] [-o out]    → JSON (no --db)
schema-generate <input> [-o out]              → JSON Schema (no --db)
schema-validate <schema> <document>           → validation report (no --db)
```

- Exit 0 on success, 1 on runtime/IO error, 2 on usage errors (clap) or missing
  `--db`.
- stdout carries only results; diagnostics go to stderr.
- `--help`/`--version` work globally.
