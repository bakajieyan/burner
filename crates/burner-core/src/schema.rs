//! Minimal JSON Schema subset for canonical JSON artifacts:
//! `type`, `required`, `properties`, `additionalProperties: false`, `items`, `enum`,
//! `const`, `minLength`, `maxLength`, `minimum`, `maximum`, `minItems`, `pattern` (prefix `^` only).

use serde_json::{Map, Value};

pub fn validate(instance: &Value, schema: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    walk(instance, schema, "$", &mut errors);
    errors
}

fn type_matches(v: &Value, t: &str) -> bool {
    match t {
        "object" => v.is_object(),
        "array" => v.is_array(),
        "string" => v.is_string(),
        "number" => v.is_number(),
        "integer" => v.as_f64().is_some_and(|n| n.fract() == 0.0),
        "boolean" => v.is_boolean(),
        "null" => v.is_null(),
        _ => false,
    }
}

fn walk(v: &Value, s: &Value, at: &str, errors: &mut Vec<String>) {
    let Some(s) = s.as_object() else {
        return;
    };
    if let Some(error) = type_error(v, s, at) {
        errors.push(error);
        return;
    }
    if s.get("enum")
        .and_then(Value::as_array)
        .is_some_and(|options| !options.contains(v))
    {
        errors.push(format!("{at}: value not in enum"));
    }
    if s.get("const").is_some_and(|c| c != v) {
        errors.push(format!("{at}: value does not equal const"));
    }
    if let Some(text) = v.as_str() {
        check_string(text, s, at, errors);
    }
    if let Some(n) = v.as_f64() {
        check_number(n, s, at, errors);
    }
    if let Some(obj) = v.as_object() {
        check_object(obj, s, at, errors);
    }
    if let Some(items) = v.as_array() {
        check_array(items, s, at, errors);
    }
}

fn type_error(v: &Value, s: &Map<String, Value>, at: &str) -> Option<String> {
    let t = s.get("type")?;
    let ok = match t {
        Value::String(t) => type_matches(v, t),
        Value::Array(ts) => ts
            .iter()
            .filter_map(Value::as_str)
            .any(|t| type_matches(v, t)),
        _ => true,
    };
    (!ok).then(|| format!("{at}: expected type {t}"))
}

fn check_string(text: &str, s: &Map<String, Value>, at: &str, errors: &mut Vec<String>) {
    let len = text.chars().count() as u64;
    if s.get("minLength")
        .and_then(Value::as_u64)
        .is_some_and(|m| len < m)
    {
        errors.push(format!("{at}: shorter than minLength"));
    }
    if s.get("maxLength")
        .and_then(Value::as_u64)
        .is_some_and(|m| len > m)
    {
        errors.push(format!("{at}: longer than maxLength"));
    }
    errors.extend(pattern_error(text, s, at));
}

fn pattern_error(text: &str, s: &Map<String, Value>, at: &str) -> Option<String> {
    let p = s.get("pattern").and_then(Value::as_str)?;
    let prefix = p.strip_prefix('^')?;
    let literal: String = prefix
        .chars()
        .take_while(|c| c.is_alphanumeric() || "-_:/".contains(*c))
        .collect();
    (!text.starts_with(&literal)).then(|| format!("{at}: does not match pattern {p}"))
}

fn check_number(n: f64, s: &Map<String, Value>, at: &str, errors: &mut Vec<String>) {
    if s.get("minimum")
        .and_then(Value::as_f64)
        .is_some_and(|m| n < m)
    {
        errors.push(format!("{at}: below minimum"));
    }
    if s.get("maximum")
        .and_then(Value::as_f64)
        .is_some_and(|m| n > m)
    {
        errors.push(format!("{at}: above maximum"));
    }
}

fn check_object(
    obj: &Map<String, Value>,
    s: &Map<String, Value>,
    at: &str,
    errors: &mut Vec<String>,
) {
    let required = s.get("required").and_then(Value::as_array);
    let missing = required
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|key| !obj.contains_key(*key));
    errors.extend(missing.map(|key| format!("{at}: missing required property {key}")));
    let props = s.get("properties").and_then(Value::as_object);
    let closed = s.get("additionalProperties") == Some(&Value::Bool(false));
    for (k, child) in obj {
        let child_schema = props.and_then(|p| p.get(k));
        check_property(k, child, child_schema, closed, at, errors);
    }
}

fn check_property(
    k: &str,
    child: &Value,
    child_schema: Option<&Value>,
    closed: bool,
    at: &str,
    errors: &mut Vec<String>,
) {
    match child_schema {
        Some(child_schema) => walk(child, child_schema, &format!("{at}.{k}"), errors),
        None if closed => errors.push(format!("{at}: additional property {k} not allowed")),
        None => {}
    }
}

fn check_array(items: &[Value], s: &Map<String, Value>, at: &str, errors: &mut Vec<String>) {
    if s.get("minItems")
        .and_then(Value::as_u64)
        .is_some_and(|m| (items.len() as u64) < m)
    {
        errors.push(format!("{at}: fewer than minItems"));
    }
    let Some(item_schema) = s.get("items") else {
        return;
    };
    for (i, item) in items.iter().enumerate() {
        walk(item, item_schema, &format!("{at}[{i}]"), errors);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn validates_subset() {
        let schema = json!({
            "type": "object",
            "required": ["id", "tags"],
            "additionalProperties": false,
            "properties": {
                "id": {"type": "string", "pattern": "^REQ-"},
                "tags": {"type": "array", "minItems": 1, "items": {"enum": ["a", "b"]}},
                "level": {"type": "integer", "minimum": 0, "maximum": 5}
            }
        });
        assert!(validate(&json!({"id": "REQ-1", "tags": ["a"], "level": 3}), &schema).is_empty());
        let errs = validate(
            &json!({"id": "X", "tags": ["c"], "level": 9, "extra": 1}),
            &schema,
        );
        assert_eq!(errs.len(), 4, "{errs:?}");
    }
}
