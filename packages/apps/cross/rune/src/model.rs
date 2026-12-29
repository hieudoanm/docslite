//! Pure document → table model: which columns a result set shows and what
//! each cell displays. No rune, no I/O — fully unit-testable.

use serde_json::Value;

/// `_id` is always the first column.
pub const ID_COLUMN: &str = "_id";
/// Total column cap: `_id` plus this many data columns. Wider documents are
/// still fully editable in the JSON pane.
pub const MAX_DATA_COLUMNS: usize = 7;
/// Cell text is truncated to this many chars with an ellipsis.
pub const CELL_PREVIEW: usize = 48;

/// The document's `_id` rendered as a string (ids are strings in docslite,
/// but be liberal about numbers/bools).
pub fn doc_id(doc: &Value) -> String {
    match doc.get("_id") {
        Some(Value::String(s)) => s.clone(),
        Some(v) if !v.is_null() => compact(v),
        _ => String::new(),
    }
}

/// Compact single-line JSON for a value.
pub fn compact(v: &Value) -> String {
    serde_json::to_string(v).unwrap_or_else(|_| String::from("<unprintable>"))
}

/// Pretty-printed JSON for the editor pane.
pub fn pretty(doc: &Value) -> String {
    serde_json::to_string_pretty(doc).unwrap_or_else(|_| String::from("{\n}\n"))
}

/// Ordered union of top-level object keys across `docs`, capped at
/// [`MAX_DATA_COLUMNS`]. `_id` is excluded — the table adds it itself.
/// Non-object documents contribute no columns.
pub fn data_columns(docs: &[Value]) -> Vec<String> {
    let mut cols: Vec<String> = Vec::new();
    for doc in docs {
        if let Some(obj) = doc.as_object() {
            for key in obj.keys() {
                if key == ID_COLUMN || cols.iter().any(|c| c == key) {
                    continue;
                }
                if cols.len() >= MAX_DATA_COLUMNS {
                    return cols;
                }
                cols.push(key.clone());
            }
        }
    }
    cols
}

/// All column ids for the table: `_id` first, then [`data_columns`].
pub fn columns(docs: &[Value]) -> Vec<String> {
    let mut cols = vec![ID_COLUMN.to_string()];
    cols.extend(data_columns(docs));
    cols
}

/// Display text for `doc` in column `col`, truncated to [`CELL_PREVIEW`].
pub fn cell_text(doc: &Value, col: &str) -> String {
    let raw = if col == ID_COLUMN {
        doc_id(doc)
    } else {
        doc.get(col).map(compact).unwrap_or_default()
    };
    truncate(&raw, CELL_PREVIEW)
}

/// Truncate to `max` chars on a char boundary, appending `…` when cut.
pub fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let cut: String = s.chars().take(max.saturating_sub(1)).collect();
    format!("{cut}…")
}

/// Parse editor JSON; returns the document only if it is a JSON object.
pub fn parse_document(text: &str) -> Result<Value, String> {
    let value: Value = serde_json::from_str(text).map_err(|e| format!("invalid JSON: {e}"))?;
    if !value.is_object() {
        return Err("document must be a JSON object".to_string());
    }
    Ok(value)
}

/// Clamp/normalise a parsed document before `replace_one`: `_id` is forced
/// back to the stored id (ids are immutable), and a missing `_id` is
/// restored so the row stays addressable.
pub fn with_stored_id(mut doc: Value, id: &str) -> Value {
    if let Some(obj) = doc.as_object_mut() {
        obj.insert(ID_COLUMN.to_string(), Value::String(id.to_string()));
    }
    doc
}
