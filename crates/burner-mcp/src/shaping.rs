use burner_core::engine::estimate_tokens;
use burner_core::BurnerEngine;
use serde_json::{json, Value};

pub const SUMMARY_BUDGET_TOKENS: usize = 2_000;
pub const HARD_CAP_TOKENS: usize = 8_000;
const DEFAULT_LIMIT: usize = 20;
pub const MAX_LIMIT: usize = 100;

/// Response contract: field projection, then summary (2k) or full (8k hard cap) budgets with blob offload.
pub fn shape(engine: &BurnerEngine, value: Value, args: &Value) -> Value {
    let value = match args.get("fields").and_then(Value::as_array) {
        Some(fields) if !fields.is_empty() => project(value, fields),
        _ => value,
    };
    let text = value.to_string();
    let tokens = estimate_tokens(&text);
    let full = args["detail"].as_str() == Some("full");
    let cap = if full {
        HARD_CAP_TOKENS
    } else {
        SUMMARY_BUDGET_TOKENS
    };
    if tokens <= cap {
        return value;
    }
    match engine.storage.write_blob(text.as_bytes()) {
        Ok(sha) => json!({
            "truncated": true,
            "tokens": tokens,
            "budget": cap,
            "blob_sha256": sha,
            "hint": "narrow with fields, limit or cursor, or page the blob with burner_blob_get"
        }),
        Err(err) => json!({"truncated": true, "tokens": tokens, "error": err.to_string()}),
    }
}

fn project(mut value: Value, fields: &[Value]) -> Value {
    let keep: Vec<&str> = fields.iter().filter_map(Value::as_str).collect();
    let Some(Value::Array(items)) = value.get_mut("items") else {
        return pick(value, &keep);
    };
    let projected = std::mem::take(items)
        .into_iter()
        .map(|item| pick(item, &keep))
        .collect();
    *items = projected;
    value
}

fn pick(value: Value, keep: &[&str]) -> Value {
    match value {
        Value::Object(m) => Value::Object(
            m.into_iter()
                .filter(|(k, _)| keep.contains(&k.as_str()))
                .collect(),
        ),
        other => other,
    }
}

pub fn page(items: Vec<Value>, args: &Value) -> Value {
    let limit = args["limit"]
        .as_u64()
        .map(|l| l as usize)
        .unwrap_or(DEFAULT_LIMIT)
        .clamp(1, MAX_LIMIT);
    let offset = args["cursor"]
        .as_str()
        .and_then(|c| c.parse::<usize>().ok())
        .or_else(|| args["cursor"].as_u64().map(|c| c as usize))
        .unwrap_or(0);
    let total = items.len();
    let slice: Vec<Value> = items.into_iter().skip(offset).take(limit).collect();
    let next = (offset + slice.len() < total).then(|| (offset + slice.len()).to_string());
    json!({"total": total, "items": slice, "next_cursor": next})
}

pub fn capped(reasons: Vec<String>, max: usize) -> Value {
    let more = reasons.len().saturating_sub(max);
    json!({"items": reasons.into_iter().take(max).collect::<Vec<_>>(), "more": more})
}
