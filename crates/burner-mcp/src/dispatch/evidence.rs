use super::Handler;
use crate::args::{gate_arg, input, list_arg, opt_gate_arg, opt_str, str_arg};
use burner_core::engine::{ApprovalInput, CheckInput, CompletenessInput, FindingInput};
use burner_core::{BurnerEngine, GateId};
use serde_json::{json, Value};

pub const TOOLS: &[(&str, Handler)] = &[
    ("burner_artifact_register", artifact_register),
    ("burner_evidence_record", evidence_record),
    ("burner_check_record", check_record),
    ("burner_approval_stage", approval_stage),
    ("burner_practice_record", practice_record),
    ("burner_json_validate", json_validate),
    ("burner_commit_lint", commit_lint),
    ("burner_completeness_assess", completeness_assess),
    ("burner_repo_audit_record", repo_audit_record),
    ("burner_finding_record", finding_record),
];

fn artifact_register(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let gate = opt_gate_arg(args)?;
    let a = engine.register_artifact(str_arg(args, "path"), str_arg(args, "kind"), gate)?;
    Ok(json!({"id": a.id, "status": "registered", "gate": a.gate, "sha256": a.sha256}))
}

fn evidence_record(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let id = engine.record_evidence(
        gate_arg(args)?,
        str_arg(args, "kind"),
        str_arg(args, "summary"),
        list_arg(args, "artifact_ids"),
        list_arg(args, "check_ids"),
        opt_str(args, "payload"),
    )?;
    Ok(json!({"id": id, "status": "recorded"}))
}

fn check_record(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let c = engine.record_check(input::<CheckInput>(args)?)?;
    Ok(json!({"id": c.id, "status": c.state.as_str()}))
}

fn approval_stage(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let a = engine.stage_approval(input::<ApprovalInput>(args)?)?;
    Ok(
        json!({"id": a.id, "status": "staged_for_human_execution", "manifest": a.staged_manifest_path, "expiry": a.expiry}),
    )
}

fn practice_record(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let id = engine.record_practice(
        str_arg(args, "practice"),
        str_arg(args, "kind"),
        str_arg(args, "summary"),
        args.get("payload").cloned().unwrap_or(Value::Null),
    )?;
    Ok(json!({"id": id, "status": "recorded"}))
}

fn json_validate(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let gate = opt_gate_arg(args)?.unwrap_or(GateId::G2);
    let (c, errors) = engine.json_validate(
        &str_arg(args, "definition_path"),
        &str_arg(args, "schema_path"),
        gate,
    )?;
    Ok(
        json!({"id": c.id, "status": c.state.as_str(), "errors": errors, "output_blob": c.output_blob_sha256}),
    )
}

fn commit_lint(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let range = opt_str(args, "range").unwrap_or_else(|| "HEAD~1..HEAD".into());
    let (c, total, bad) = engine.commit_lint(&range)?;
    let b = engine.branch_lint(opt_str(args, "branch"))?;
    Ok(json!({
        "commits": {"id": c.id, "status": c.state.as_str(), "total": total, "nonconforming": bad},
        "branch": {"id": b.id, "status": b.state.as_str(), "summary": b.summary},
    }))
}

fn completeness_assess(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let id = engine.assess_completeness(input::<CompletenessInput>(args)?)?;
    Ok(json!({"id": id, "status": "recorded"}))
}

fn repo_audit_record(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let id = engine.record_repo_audit(
        &str_arg(args, "label"),
        str_arg(args, "statement"),
        opt_str(args, "evidence_ref"),
    )?;
    Ok(json!({"id": id, "status": "recorded"}))
}

fn finding_record(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let f = engine.record_finding(input::<FindingInput>(args)?)?;
    Ok(json!({"id": f.id, "status": format!("{:?}", f.status).to_lowercase()}))
}
