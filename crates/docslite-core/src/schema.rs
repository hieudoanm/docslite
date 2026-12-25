use std::io;

use serde_json::{Map, Value, json};

fn invalid_input(err: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, err.to_string())
}

fn schema_type(schema: &Value) -> Option<&str> {
    schema.get("type").and_then(Value::as_str)
}

fn type_schema(kind: &str) -> Value {
    json!({ "type": kind })
}

fn merge_required(a: &Value, b: &Value) -> Vec<Value> {
    let b_required = b
        .as_array()
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .collect::<std::collections::BTreeSet<_>>()
        })
        .unwrap_or_default();
    let mut values = a
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|key| b_required.contains(key))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    values.sort();
    values.dedup();
    values.into_iter().map(Value::String).collect()
}

fn merge_object_schemas(a: &Value, b: &Value) -> Value {
    let mut properties = Map::new();
    let empty = Map::new();
    let a_props = a
        .get("properties")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    let b_props = b
        .get("properties")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    for key in a_props.keys().chain(b_props.keys()) {
        if properties.contains_key(key) {
            continue;
        }
        let merged = match (a_props.get(key), b_props.get(key)) {
            (Some(left), Some(right)) => merge_schemas(left, right),
            (Some(left), None) => left.clone(),
            (None, Some(right)) => right.clone(),
            (None, None) => unreachable!(),
        };
        properties.insert(key.clone(), merged);
    }
    json!({
        "type": "object",
        "properties": Value::Object(properties),
        "required": merge_required(
            a.get("required").unwrap_or(&Value::Null),
            b.get("required").unwrap_or(&Value::Null),
        ),
    })
}

fn merge_array_schemas(a: &Value, b: &Value) -> Value {
    let mut out = Map::new();
    out.insert("type".into(), Value::String("array".into()));
    match (a.get("items"), b.get("items")) {
        (Some(left), Some(right)) => {
            out.insert("items".into(), merge_schemas(left, right));
        }
        (Some(items), None) | (None, Some(items)) => {
            out.insert("items".into(), items.clone());
        }
        (None, None) => {}
    }
    Value::Object(out)
}

fn flatten_any_of(schemas: Vec<Value>) -> Vec<Value> {
    let mut out = Vec::new();
    for schema in schemas {
        if let Some(items) = schema.get("anyOf").and_then(Value::as_array) {
            out.extend(items.iter().cloned());
        } else {
            out.push(schema);
        }
    }
    out
}

fn merge_schemas(a: &Value, b: &Value) -> Value {
    if a == b {
        return a.clone();
    }
    match (schema_type(a), schema_type(b)) {
        (Some("integer"), Some("number")) | (Some("number"), Some("integer")) => {
            type_schema("number")
        }
        (Some("object"), Some("object")) => merge_object_schemas(a, b),
        (Some("array"), Some("array")) => merge_array_schemas(a, b),
        (Some(left), Some(right)) if left == right => a.clone(),
        _ => json!({ "anyOf": flatten_any_of(vec![a.clone(), b.clone()]) }),
    }
}

fn infer_schema(value: &Value) -> Value {
    match value {
        Value::Null => type_schema("null"),
        Value::Bool(_) => type_schema("boolean"),
        Value::Number(n) if n.is_i64() || n.is_u64() => type_schema("integer"),
        Value::Number(_) => type_schema("number"),
        Value::String(_) => type_schema("string"),
        Value::Array(items) => {
            let mut merged = None;
            for item in items {
                let schema = infer_schema(item);
                merged = Some(match merged {
                    None => schema,
                    Some(existing) => merge_schemas(&existing, &schema),
                });
            }
            let mut out = Map::new();
            out.insert("type".into(), Value::String("array".into()));
            if let Some(items) = merged {
                out.insert("items".into(), items);
            }
            Value::Object(out)
        }
        Value::Object(obj) => {
            let properties = obj
                .iter()
                .map(|(key, value)| (key.clone(), infer_schema(value)))
                .collect::<Map<_, _>>();
            let required = obj.keys().cloned().map(Value::String).collect::<Vec<_>>();
            json!({
                "type": "object",
                "properties": Value::Object(properties),
                "required": Value::Array(required),
            })
        }
    }
}

/// Generate a draft 2020-12 JSON Schema by inferring types from one JSON value.
///
/// All object keys present in the sample are marked required. Array item schemas
/// are merged across the sample; mixed scalar shapes become an `anyOf` schema.
pub fn generate_json_schema(value: &Value) -> Value {
    let mut schema = infer_schema(value);
    if let Some(obj) = schema.as_object_mut() {
        obj.insert(
            "$schema".into(),
            Value::String("https://json-schema.org/draft/2020-12/schema".into()),
        );
    }
    schema
}

/// Validate `instance` against a JSON Schema and return a structured report:
/// `{"valid": bool, "errors": [{"path": "...", "message": "..."}]}`.
///
/// An invalid schema is returned as an `Err`; validation failures are data in
/// the report so callers can inspect every error.
pub fn validate_json_schema(schema: &Value, instance: &Value) -> io::Result<Value> {
    let validator = jsonschema::validator_for(schema).map_err(invalid_input)?;
    let errors = validator
        .iter_errors(instance)
        .map(|error| {
            json!({
                "path": error.instance_path().to_string(),
                "message": error.to_string(),
            })
        })
        .collect::<Vec<_>>();
    Ok(json!({
        "valid": errors.is_empty(),
        "errors": errors,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn generates_schema_from_document() {
        let schema = generate_json_schema(&json!({
            "name": "Ada",
            "age": 36,
            "score": 9.5,
            "active": true,
            "tags": ["admin"],
            "address": {"city": "HN"}
        }));
        assert_eq!(
            schema["$schema"],
            "https://json-schema.org/draft/2020-12/schema"
        );
        assert_eq!(schema["type"], "object");
        assert_eq!(schema["properties"]["age"], json!({"type": "integer"}));
        assert_eq!(schema["properties"]["score"], json!({"type": "number"}));
        assert_eq!(
            schema["properties"]["tags"],
            json!({"type": "array", "items": {"type": "string"}})
        );
        assert_eq!(
            schema["properties"]["address"]["properties"]["city"],
            json!({"type": "string"})
        );
    }

    #[test]
    fn array_object_required_fields_are_intersected() {
        let schema = generate_json_schema(
            &json!({"items": [{"a": 1, "common": true}, {"b": 2, "common": false}]}),
        );
        let items = &schema["properties"]["items"]["items"];
        assert_eq!(items["type"], "object");
        assert_eq!(items["required"], json!(["common"]));
        assert_eq!(items["properties"]["a"], json!({"type": "integer"}));
        assert_eq!(items["properties"]["b"], json!({"type": "integer"}));
    }

    #[test]
    fn mixed_array_scalars_use_any_of() {
        let schema = generate_json_schema(&json!({"values": [1, "two", null]}));
        let items = &schema["properties"]["values"]["items"];
        assert!(items.get("anyOf").is_some());
    }

    #[test]
    fn validates_instances_with_structured_errors() {
        let schema = json!({
            "type": "object",
            "properties": {"age": {"type": "integer", "minimum": 30}},
            "required": ["age"]
        });
        let valid = validate_json_schema(&schema, &json!({"age": 36})).unwrap();
        assert_eq!(valid, json!({"valid": true, "errors": []}));

        let invalid = validate_json_schema(&schema, &json!({"age": 20})).unwrap();
        assert_eq!(invalid["valid"], false);
        assert_eq!(invalid["errors"][0]["path"], "/age");
        assert!(
            invalid["errors"][0]["message"]
                .as_str()
                .unwrap()
                .contains("minimum")
        );
    }

    #[test]
    fn invalid_schema_is_an_error() {
        assert!(validate_json_schema(&json!({"type": "not-a-type"}), &json!(1)).is_err());
    }
}
