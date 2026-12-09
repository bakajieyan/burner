use super::Handler;
use crate::args::{input, list_arg, opt_str, str_arg};
use burner_core::engine::KbSubmitInput;
use burner_core::{BurnerEngine, PolicyLayer, PolicyLayerKind};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const TOOLS: &[(&str, Handler)] = &[
    ("burner_kb_submit", kb_submit),
    ("burner_kb_advance", kb_advance),
    ("burner_maturity_record", maturity_record),
    ("burner_tracker_link", tracker_link),
    ("burner_tracker_intake", tracker_intake),
    ("burner_tracker_sync", tracker_sync),
    ("burner_policy_layer_set", policy_layer_set),
    ("burner_policy_effective", policy_effective),
    ("burner_killswitch_check", killswitch_check),
    ("burner_control_plane_sync", control_plane_sync),
];

fn kb_submit(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let id = engine.kb_submit(input::<KbSubmitInput>(args)?)?;
    Ok(json!({"id": id, "status": "Candidate"}))
}

fn kb_advance(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let id = str_arg(args, "id");
    let stage = engine.kb_advance(&id, &str_arg(args, "to"), &str_arg(args, "by"))?;
    Ok(json!({"id": id, "status": format!("{stage:?}")}))
}

fn maturity_record(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let level = args["level"]
        .as_u64()
        .ok_or("level must be an integer 0-5")?;
    let id = engine.record_maturity(
        str_arg(args, "discipline"),
        level.min(255) as u8,
        list_arg(args, "evidence_ids"),
    )?;
    Ok(json!({"id": id, "status": "recorded"}))
}

fn tracker_link(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let id = engine.link_tracker(
        str_arg(args, "tracker"),
        str_arg(args, "external_id"),
        opt_str(args, "url"),
    )?;
    Ok(json!({"id": id, "status": "linked", "untrusted_input": true}))
}

fn tracker_intake(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let fields = text_fields(&args["fields"]);
    let link = str_arg(args, "link_id");
    let (accepted, conflicts) = engine.tracker_intake(&link, fields)?;
    Ok(json!({"id": link, "status": "ingested", "accepted": accepted, "conflicts": conflicts}))
}

fn text_fields(fields: &Value) -> BTreeMap<String, String> {
    let Some(map) = fields.as_object() else {
        return BTreeMap::new();
    };
    map.iter()
        .map(|(k, v)| {
            (
                k.clone(),
                v.as_str()
                    .map(str::to_string)
                    .unwrap_or_else(|| v.to_string()),
            )
        })
        .collect()
}

fn tracker_sync(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let (key, created) = engine.tracker_sync(
        &str_arg(args, "link_id"),
        &str_arg(args, "artifact_id"),
        opt_str(args, "revision"),
        &str_arg(args, "summary"),
        list_arg(args, "evidence_ids"),
    )?;
    Ok(json!({"id": key, "status": if created { "queued" } else { "duplicate" }}))
}

fn policy_layer_set(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let kind =
        PolicyLayerKind::parse(&str_arg(args, "kind")).ok_or("kind must be project or user")?;
    let mut layer_value = args.get("layer").cloned().unwrap_or(json!({}));
    layer_value["kind"] = serde_json::to_value(kind).map_err(|e| e.to_string())?;
    if layer_value.get("version").is_none() {
        layer_value["version"] = json!("1");
    }
    let layer: PolicyLayer =
        serde_json::from_value(layer_value).map_err(|e| format!("invalid layer: {e}"))?;
    let eff = engine.set_policy_layer(layer)?;
    Ok(
        json!({"id": format!("{kind:?}").to_lowercase(), "status": "set", "conflicts": eff.conflicts}),
    )
}

fn policy_effective(engine: &BurnerEngine, _args: &Value) -> Result<Value, String> {
    serde_json::to_value(engine.effective_policy()?).map_err(|e| e.to_string())
}

fn killswitch_check(engine: &BurnerEngine, _args: &Value) -> Result<Value, String> {
    let ks = engine.check_kill_switches()?;
    Ok(json!({"active": ks.len(), "items": ks}))
}

fn control_plane_sync(engine: &BurnerEngine, _args: &Value) -> Result<Value, String> {
    serde_json::to_value(engine.sync_control_plane()?).map_err(|e| e.to_string())
}
