use super::Handler;
use crate::args::str_arg;
use crate::shaping::{page, HARD_CAP_TOKENS, MAX_LIMIT};
use burner_core::BurnerEngine;
use serde_json::{json, Value};

pub const TOOLS: &[(&str, Handler)] = &[
    ("burner_docs_validate", docs_validate),
    ("burner_docs_scaffold", docs_scaffold),
    ("burner_audit_tail", audit_tail),
    ("burner_guard_report", guard_report),
    ("burner_blob_get", blob_get),
];

fn docs_validate(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let r = engine.docs_validate();
    let mut problems: Vec<Value> = Vec::new();
    for (kind, list) in [
        ("missing", &r.missing),
        ("stub", &r.stubs),
        ("unlabeled", &r.unlabeled),
        ("empty_collection", &r.empty_collections),
    ] {
        problems.extend(list.iter().map(|p| json!({"path": p, "problem": kind})));
    }
    let mut out = page(problems, args);
    out["valid"] = json!(r.valid);
    out["required"] = json!(r.required);
    out["present"] = json!(r.present);
    Ok(out)
}

fn docs_scaffold(engine: &BurnerEngine, _args: &Value) -> Result<Value, String> {
    let created = engine.docs_scaffold()?;
    Ok(
        json!({"id": "docs", "status": "scaffolded", "created": created.len(), "note": "stubs never satisfy G3/G12; replace their content and remove the stub marker"}),
    )
}

fn audit_tail(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let limit = args["limit"]
        .as_u64()
        .unwrap_or(10)
        .clamp(1, MAX_LIMIT as u64) as usize;
    let (valid, entries) = engine.audit_tail(limit)?;
    Ok(json!({"chain_valid": valid, "items": entries}))
}

fn guard_report(engine: &BurnerEngine, _args: &Value) -> Result<Value, String> {
    let counts = engine.guard_report()?;
    Ok(json!({"total": counts.values().sum::<usize>(), "by_guard": counts}))
}

fn blob_get(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let text = engine.read_blob(&str_arg(args, "sha256"))?;
    let offset = args["offset"].as_u64().unwrap_or(0) as usize;
    let length = args["length"]
        .as_u64()
        .unwrap_or(6_000)
        .clamp(1, (HARD_CAP_TOKENS * 4 - 1_000) as u64) as usize;
    let chunk: String = text.chars().skip(offset).take(length).collect();
    let total = text.chars().count();
    let next = (offset + chunk.chars().count() < total).then(|| offset + chunk.chars().count());
    Ok(json!({"total_chars": total, "offset": offset, "text": chunk, "next_offset": next}))
}
