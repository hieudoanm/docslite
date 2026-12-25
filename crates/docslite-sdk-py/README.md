# docslite-sdk-py

Python SDK for [docslite](https://github.com/hieudoanm/docslite) — PyO3 bindings
over `docslite-core`, packaged with maturin as the `docslite` Python package
(`docslite._core` extension + a dict-based wrapper in `python/docslite/`).

## Build & install

```bash
cd crates/docslite-sdk-py
uv tool run maturin build --release --out dist   # or: pip install maturin && maturin build
pip install dist/docslite-*.whl
```

Editable/dev install straight from source:

```bash
pip install -e .        # maturin backend builds the extension in place
```

Requires Python ≥ 3.11 and a Rust toolchain. The extension uses the stable ABI
(`abi3-py311`), so one wheel works across Python 3.11+ patch releases.

## Usage

```python
import docslite

db = docslite.connect("app.docslite")  # file-backed; docslite.Db.memory() for RAM

db.insert("users", {"name": "Ada", "age": 36, "tags": ["eng"]})
db.insert_many("users", [{"name": "Bob", "age": 28}])

db.find("users", {"age": {"$gte": 30}})
db.find("users", sort={"age": -1}, limit=10, projection={"name": 1})
db.find_one("users", {"name": "Ada"})
db.count("users")

db.update("users", {"name": "Ada"}, {"$set": {"vip": True}})
db.upsert("users", {"name": "Cy"}, {"$set": {"age": 40}})
db.remove("users", {"age": {"$lt": 18}})
db.drop("old_collection")

db.collections()
data = db.export()          # {"collection": [doc, ...]}
db.import_(data)            # merge by _id
db.compact()                # rewrite file in current format

# Standalone data utilities:
xml = docslite.json_to_xml({"user": {"name": "Ada", "age": 36}}, "user")
data = docslite.xml_to_json(xml)
schema = docslite.generate_json_schema({"name": "Ada", "age": 36})
report = docslite.validate_json_schema(schema, {"name": "Ada", "age": 36})
```

All filters/updates are the same Mongo-ish JSON docslite accepts on the CLI
(`$eq $ne $gt $gte $lt $lte $in $nin $exists $regex`, `$and`/`$or`/`$nor`,
dotted paths; updates `$set`/`$unset`/`$inc`/`$mul`/`$push`/`$addToSet`/`$pull`/
`$rename`/`$setOnInsert`).

## Layout

- `src/lib.rs` — `docslite._core`: PyO3 classes, JSON-string FFI boundary.
- `python/docslite/__init__.py` — `Db`/`connect`: dict-based Python API.
- The `extension-module` cargo feature is enabled only for maturin builds so
  `cargo build/test --workspace` still links libpython for tests.
