use std::collections::BTreeMap;
use std::io::{self, Write};

use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};
use quick_xml::{Reader, Writer, XmlVersion};
use serde_json::{Map, Value};

fn invalid_input(msg: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, msg.into())
}

fn invalid_data(err: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, err.to_string())
}

fn valid_xml_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_alphabetic() || first == '_' || first == ':')
        && chars.all(|c| c.is_alphanumeric() || matches!(c, '_' | ':' | '-' | '.'))
}

fn check_xml_name(name: &str) -> io::Result<()> {
    if valid_xml_name(name) {
        Ok(())
    } else {
        Err(invalid_input(format!(
            "{name:?} is not a valid XML element or attribute name"
        )))
    }
}

fn scalar_text(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        Value::Array(_) | Value::Object(_) => value.to_string(),
    }
}

fn write_text<W: Write>(writer: &mut Writer<W>, text: &str) -> io::Result<()> {
    if !text.is_empty() {
        writer.write_event(Event::Text(BytesText::new(text)))?;
    }
    Ok(())
}

fn write_object_contents<W: Write>(
    writer: &mut Writer<W>,
    obj: &Map<String, Value>,
) -> io::Result<()> {
    for (key, value) in obj {
        if key.starts_with('@') || key == "#text" {
            continue;
        }
        check_xml_name(key)?;
        write_element(writer, key, value)?;
    }
    Ok(())
}

fn write_element<W: Write>(writer: &mut Writer<W>, name: &str, value: &Value) -> io::Result<()> {
    check_xml_name(name)?;
    match value {
        Value::Object(obj) => {
            let mut start = BytesStart::new(name.to_owned());
            for (key, value) in obj {
                if let Some(attr) = key.strip_prefix('@') {
                    check_xml_name(attr)?;
                    start.push_attribute((attr, scalar_text(value).as_str()));
                }
            }
            let text = obj.get("#text").map(scalar_text).unwrap_or_default();
            let has_children = obj.keys().any(|k| !k.starts_with('@') && k != "#text");
            if text.is_empty() && !has_children {
                writer.write_event(Event::Empty(start))?;
                return Ok(());
            }
            writer.write_event(Event::Start(start.borrow()))?;
            write_text(writer, &text)?;
            write_object_contents(writer, obj)?;
            writer.write_event(Event::End(BytesEnd::new(name.to_owned())))?;
        }
        Value::Array(items) => {
            if items.is_empty() {
                writer.write_event(Event::Empty(BytesStart::new(name.to_owned())))?;
                return Ok(());
            }
            writer.write_event(Event::Start(BytesStart::new(name.to_owned())))?;
            for item in items {
                write_element(writer, "item", item)?;
            }
            writer.write_event(Event::End(BytesEnd::new(name.to_owned())))?;
        }
        Value::Null => {
            writer.write_event(Event::Empty(BytesStart::new(name.to_owned())))?;
        }
        scalar => {
            writer.write_event(Event::Start(BytesStart::new(name.to_owned())))?;
            write_text(writer, &scalar_text(scalar))?;
            writer.write_event(Event::End(BytesEnd::new(name.to_owned())))?;
        }
    }
    Ok(())
}

/// Convert JSON to XML using a deterministic element mapping.
///
/// Object keys become child elements, arrays become repeated `<item>` children,
/// keys starting with `@` become attributes, and `#text` becomes element text.
/// A single top-level object key matching `root_name` is treated as the root
/// element's content. XML names must be valid XML names; conversion is intended
/// for data-shaped XML rather than arbitrary document markup.
pub fn json_to_xml(value: &Value, root_name: &str) -> io::Result<String> {
    check_xml_name(root_name)?;
    let mut writer = Writer::new_with_indent(Vec::new(), ' ', 2);
    writer.write_event(Event::Decl(quick_xml::events::BytesDecl::new(
        "1.0",
        Some("UTF-8"),
        None,
    )))?;
    let document = match value {
        Value::Object(obj) if obj.len() == 1 && obj.contains_key(root_name) => {
            obj.get(root_name).expect("checked above")
        }
        _ => value,
    };
    write_element(&mut writer, root_name, document)?;
    let bytes = writer.into_inner();
    let mut xml = String::from_utf8(bytes).map_err(invalid_data)?;
    if !xml.ends_with('\n') {
        xml.push('\n');
    }
    Ok(xml)
}

fn number_text(s: &str) -> Option<Value> {
    if s.is_empty() || (s.starts_with('0') && s.len() > 1 && !s.starts_with("0.")) {
        return None;
    }
    if !s.contains(['.', 'e', 'E']) {
        if let Ok(n) = s.parse::<i64>() {
            return Some(Value::from(n));
        }
        if let Ok(n) = s.parse::<u64>() {
            return Some(Value::from(n));
        }
    }
    s.parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .and_then(serde_json::Number::from_f64)
        .map(Value::Number)
}

fn infer_scalar(text: &str, infer: bool) -> Value {
    if text.is_empty() {
        return Value::Null;
    }
    if !infer {
        return Value::String(text.to_owned());
    }
    match text {
        "true" => return Value::Bool(true),
        "false" => return Value::Bool(false),
        "null" => return Value::Null,
        _ => {}
    }
    number_text(text).unwrap_or_else(|| Value::String(text.to_owned()))
}

fn element_name(start: &BytesStart<'_>) -> io::Result<String> {
    Ok(start.name().as_ref().to_owned())
}

fn end_name(end: &quick_xml::events::BytesEnd<'_>) -> io::Result<String> {
    Ok(end.name().as_ref().to_owned())
}

fn attrs(start: &BytesStart<'_>, infer: bool) -> io::Result<Map<String, Value>> {
    let mut out = Map::new();
    for attr in start.attributes() {
        let attr = attr.map_err(invalid_data)?;
        let key = attr.key.as_ref().to_owned();
        let value = attr
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(invalid_data)?;
        out.insert(format!("@{key}"), infer_scalar(&value, infer));
    }
    Ok(out)
}

fn finish_element(
    mut obj: Map<String, Value>,
    children: BTreeMap<String, Vec<Value>>,
    text: String,
    infer: bool,
) -> Value {
    for (key, mut values) in children {
        let value = if values.len() == 1 {
            values.pop().expect("len checked")
        } else {
            Value::Array(values)
        };
        obj.insert(key, value);
    }
    if obj.is_empty() {
        return infer_scalar(text.trim(), infer);
    }
    let text = text.trim();
    if !text.is_empty() {
        obj.insert("#text".into(), infer_scalar(text, infer));
    }
    Value::Object(obj)
}

fn resolve_reference(reference: &str) -> io::Result<&'static str> {
    quick_xml::escape::resolve_predefined_entity(reference).ok_or_else(|| {
        invalid_input(format!(
            "unsupported XML entity reference &{reference}; (only predefined entities are supported)"
        ))
    })
}

fn resolve_char_reference(reference: &str) -> io::Result<Option<char>> {
    let digits = reference.strip_prefix('#');
    let Some(digits) = digits else {
        return Ok(None);
    };
    let (radix, digits) = if let Some(hex) = digits.strip_prefix(['x', 'X']) {
        (16, hex)
    } else {
        (10, digits)
    };
    let n = u32::from_str_radix(digits, radix).map_err(invalid_data)?;
    char::from_u32(n)
        .ok_or_else(|| invalid_input(format!("invalid XML character reference &{reference};")))
        .map(Some)
}

fn push_text(text: &mut String, part: &str) {
    if part.trim().is_empty() {
        return;
    }
    text.push_str(part);
}

fn parse_element(
    reader: &mut Reader<&[u8]>,
    start: BytesStart<'_>,
    infer: bool,
) -> io::Result<(String, Value)> {
    let name = element_name(&start)?;
    let obj = attrs(&start, infer)?;
    let mut children = BTreeMap::new();
    let mut text = String::new();
    loop {
        match reader.read_event().map_err(invalid_data)? {
            Event::Start(child) => {
                let (child_name, value) = parse_element(reader, child, infer)?;
                children
                    .entry(child_name)
                    .or_insert_with(Vec::new)
                    .push(value);
            }
            Event::Empty(child) => {
                let child_name = element_name(&child)?;
                let value =
                    finish_element(attrs(&child, infer)?, BTreeMap::new(), String::new(), infer);
                children
                    .entry(child_name)
                    .or_insert_with(Vec::new)
                    .push(value);
            }
            Event::Text(part) => push_text(&mut text, &part.xml10_content()),
            Event::CData(part) => push_text(&mut text, part.as_ref()),
            Event::GeneralRef(reference) => {
                let reference = reference.xml10_content();
                if let Some(ch) = resolve_char_reference(&reference)? {
                    text.push(ch);
                } else {
                    text.push_str(resolve_reference(&reference)?);
                }
            }
            Event::End(end) => {
                if end_name(&end)? == name {
                    break;
                }
                return Err(invalid_data(format!("unexpected closing tag for {name}")));
            }
            Event::Eof => return Err(invalid_data("unexpected end of XML inside element")),
            Event::Comment(_) | Event::PI(_) | Event::Decl(_) | Event::DocType(_) => {}
        }
    }

    if obj.is_empty() && text.trim().is_empty() && children.len() == 1 {
        if let Some(items) = children.get("item") {
            return Ok((name, Value::Array(items.clone())));
        }
    }
    Ok((name, finish_element(obj, children, text, infer)))
}

/// Convert XML to JSON using the inverse of [`json_to_xml`]'s mapping.
///
/// The returned object always contains the root element name as its only key.
/// Scalar-looking text is inferred as JSON booleans, null and numbers unless
/// `infer_scalars` is false; XML has no native scalar types, so this inference
/// is heuristic. Repeated sibling elements become arrays, attributes are
/// prefixed with `@`, and mixed text is stored in `#text`.
pub fn xml_to_json_with_options(xml: &str, infer_scalars: bool) -> io::Result<Value> {
    let mut reader = Reader::from_str(xml);
    let mut root = None;
    loop {
        match reader.read_event().map_err(invalid_data)? {
            Event::Start(start) => {
                if root.is_some() {
                    return Err(invalid_input("XML must contain exactly one root element"));
                }
                root = Some(parse_element(&mut reader, start, infer_scalars)?);
            }
            Event::Empty(start) => {
                if root.is_some() {
                    return Err(invalid_input("XML must contain exactly one root element"));
                }
                let name = element_name(&start)?;
                let value = finish_element(
                    attrs(&start, infer_scalars)?,
                    BTreeMap::new(),
                    String::new(),
                    infer_scalars,
                );
                root = Some((name, value));
            }
            Event::Text(text) if !text.xml10_content().trim().is_empty() => {
                return Err(invalid_input("text outside the XML root element"));
            }
            Event::Eof => break,
            Event::GeneralRef(_) => {
                return Err(invalid_input(
                    "entity reference outside the XML root element",
                ));
            }
            Event::End(_) => return Err(invalid_data("unexpected closing tag")),
            Event::CData(_)
            | Event::Comment(_)
            | Event::PI(_)
            | Event::Decl(_)
            | Event::DocType(_)
            | Event::Text(_) => {}
        }
    }
    let (name, value) = root.ok_or_else(|| invalid_input("XML document has no root element"))?;
    let mut out = Map::new();
    out.insert(name, value);
    Ok(Value::Object(out))
}

/// Convert XML to JSON, inferring scalar-looking text as booleans, nulls and
/// numbers. Use [`xml_to_json_with_options`] with `false` to keep every scalar
/// as a string.
pub fn xml_to_json(xml: &str) -> io::Result<Value> {
    xml_to_json_with_options(xml, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn json_to_xml_data_mapping() {
        let xml = json_to_xml(
            &json!({"user": {"name": "Ada", "age": 36, "tags": ["admin", "dev"], "active": true}}),
            "user",
        )
        .unwrap();
        assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
        assert!(xml.contains("<name>Ada</name>"));
        assert!(xml.contains("<age>36</age>"));
        assert!(xml.contains("<tags>"));
        assert!(xml.contains("<item>admin</item>"));
        assert!(!xml.contains("<user>\n  <user>"));
    }

    #[test]
    fn xml_to_json_infers_scalars_and_arrays() {
        let json = xml_to_json(
            r#"<user active="true"><name>Ada</name><age>36</age><tags><item>admin</item><item>dev</item></tags></user>"#,
        )
        .unwrap();
        assert_eq!(
            json,
            json!({"user": {"@active": true, "name": "Ada", "age": 36, "tags": ["admin", "dev"]}})
        );
    }

    #[test]
    fn xml_to_json_can_preserve_strings() {
        let json =
            xml_to_json_with_options("<user><age>36</age><active>true</active></user>", false)
                .unwrap();
        assert_eq!(json, json!({"user": {"age": "36", "active": "true"}}));
    }

    #[test]
    fn xml_entities_and_mixed_text() {
        let json = xml_to_json("<doc><title>A &amp; B</title>tail</doc>").unwrap();
        assert_eq!(json, json!({"doc": {"title": "A & B", "#text": "tail"}}));
    }

    #[test]
    fn invalid_xml_is_an_error() {
        assert!(xml_to_json("<root><open></root>").is_err());
        assert!(xml_to_json("plain text").is_err());
    }
}
