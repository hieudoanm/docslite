//! PyO3 bindings for `docslite-core` — the `docslite._core` extension module.
//!
//! All documents, filters and updates cross the FFI boundary as JSON strings;
//! the `docslite` Python package (`python/docslite/__init__.py`) wraps these
//! with a dict-based API.

use std::io;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use serde_json::Value;

fn parse(s: &str) -> PyResult<Value> {
    serde_json::from_str(s).map_err(|e| PyValueError::new_err(e.to_string()))
}

fn to_json(v: &Value) -> PyResult<String> {
    serde_json::to_string(v).map_err(|e| PyValueError::new_err(e.to_string()))
}

fn io_err(e: io::Error) -> PyErr {
    PyValueError::new_err(e.to_string())
}

/// `{"field": 1|-1}` object → `FindOpts::sort` entries.
fn parse_sort(s: Option<&str>) -> PyResult<Vec<(String, bool)>> {
    let Some(s) = s else { return Ok(Vec::new()) };
    let v = parse(s)?;
    let obj = v
        .as_object()
        .ok_or_else(|| PyValueError::new_err("sort must be a JSON object"))?;
    obj.iter()
        .map(|(field, dir)| {
            let asc = dir.as_i64().map(|n| n >= 0).unwrap_or(true);
            Ok((field.clone(), asc))
        })
        .collect()
}

#[pyclass(name = "_Db", module = "docslite._core")]
struct PyDb {
    inner: docslite::Db,
}

#[pymethods]
impl PyDb {
    #[new]
    fn new(path: &str) -> PyResult<Self> {
        Ok(Self {
            inner: docslite::Db::open(path).map_err(io_err)?,
        })
    }

    #[staticmethod]
    fn memory() -> Self {
        Self {
            inner: docslite::Db::memory(),
        }
    }

    fn insert(&mut self, collection: &str, doc: &str) -> PyResult<String> {
        self.inner.insert(collection, parse(doc)?).map_err(io_err)
    }

    fn insert_many(&mut self, collection: &str, docs: &str) -> PyResult<String> {
        let docs = parse(docs)?;
        let arr = docs
            .as_array()
            .ok_or_else(|| PyValueError::new_err("docs must be a JSON array"))?;
        let ids = self
            .inner
            .insert_many(collection, arr.clone())
            .map_err(io_err)?;
        to_json(&Value::Array(ids.into_iter().map(Value::String).collect()))
    }

    #[pyo3(signature = (collection, filter="{}", sort=None, skip=0, limit=None, projection=None))]
    fn find(
        &self,
        collection: &str,
        filter: &str,
        sort: Option<&str>,
        skip: usize,
        limit: Option<usize>,
        projection: Option<&str>,
    ) -> PyResult<String> {
        let opts = docslite::FindOpts {
            sort: parse_sort(sort)?,
            skip,
            limit,
            projection: projection.map(parse).transpose()?,
        };
        let docs = self.inner.find_opts(collection, &parse(filter)?, &opts);
        to_json(&Value::Array(docs))
    }

    fn find_one(&self, collection: &str, filter: &str) -> PyResult<Option<String>> {
        self.inner
            .find_one(collection, &parse(filter)?)
            .map(|d| to_json(&d))
            .transpose()
    }

    fn distinct(&self, collection: &str, field: &str) -> PyResult<String> {
        to_json(&Value::Array(self.inner.distinct(collection, field)))
    }

    fn update(&mut self, collection: &str, filter: &str, update: &str) -> PyResult<bool> {
        self.inner
            .update(collection, &parse(filter)?, &parse(update)?)
            .map_err(io_err)
    }

    fn update_many(&mut self, collection: &str, filter: &str, update: &str) -> PyResult<usize> {
        self.inner
            .update_many(collection, &parse(filter)?, &parse(update)?)
            .map_err(io_err)
    }

    fn upsert(&mut self, collection: &str, filter: &str, update: &str) -> PyResult<Option<String>> {
        self.inner
            .upsert(collection, &parse(filter)?, &parse(update)?)
            .map_err(io_err)
    }

    fn replace_one(&mut self, collection: &str, filter: &str, doc: &str) -> PyResult<bool> {
        self.inner
            .replace_one(collection, &parse(filter)?, parse(doc)?)
            .map_err(io_err)
    }

    fn remove(&mut self, collection: &str, filter: &str) -> PyResult<usize> {
        self.inner
            .remove(collection, &parse(filter)?)
            .map_err(io_err)
    }

    fn remove_one(&mut self, collection: &str, filter: &str) -> PyResult<bool> {
        self.inner
            .remove_one(collection, &parse(filter)?)
            .map_err(io_err)
    }

    fn drop_collection(&mut self, collection: &str) -> PyResult<bool> {
        self.inner.drop_collection(collection).map_err(io_err)
    }

    fn drop(&mut self, collection: &str) -> PyResult<bool> {
        self.drop_collection(collection)
    }

    fn count(&self, collection: &str, filter: &str) -> PyResult<usize> {
        Ok(self.inner.count(collection, &parse(filter)?))
    }

    fn collections(&self) -> PyResult<String> {
        to_json(&Value::Array(
            self.inner
                .collections()
                .into_iter()
                .map(|c| Value::String(c.to_owned()))
                .collect(),
        ))
    }

    fn export(&self) -> PyResult<String> {
        to_json(&self.inner.export())
    }

    fn import(&mut self, data: &str) -> PyResult<usize> {
        self.inner.import(&parse(data)?).map_err(io_err)
    }

    fn compact(&mut self) -> PyResult<()> {
        self.inner.compact().map_err(io_err)
    }
}

#[pyfunction]
#[pyo3(signature = (doc, root_name="root"))]
fn json_to_xml(doc: &str, root_name: &str) -> PyResult<String> {
    docslite::json_to_xml(&parse(doc)?, root_name).map_err(io_err)
}

#[pyfunction]
#[pyo3(signature = (xml, infer_scalars=true))]
fn xml_to_json(xml: &str, infer_scalars: bool) -> PyResult<String> {
    let value = docslite::xml_to_json_with_options(xml, infer_scalars).map_err(io_err)?;
    to_json(&value)
}

#[pyfunction]
fn generate_json_schema(doc: &str) -> PyResult<String> {
    to_json(&docslite::generate_json_schema(&parse(doc)?))
}

#[pyfunction]
fn validate_json_schema(schema: &str, doc: &str) -> PyResult<String> {
    let report = docslite::validate_json_schema(&parse(schema)?, &parse(doc)?).map_err(io_err)?;
    to_json(&report)
}

#[pymodule]
fn _core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyDb>()?;
    m.add_function(wrap_pyfunction!(json_to_xml, m)?)?;
    m.add_function(wrap_pyfunction!(xml_to_json, m)?)?;
    m.add_function(wrap_pyfunction!(generate_json_schema, m)?)?;
    m.add_function(wrap_pyfunction!(validate_json_schema, m)?)?;
    Ok(())
}
