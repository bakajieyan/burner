use super::Handler;
use crate::args::{input, str_arg};
use burner_core::engine::{ContractInput, ReceiptInput};
use burner_core::BurnerEngine;
use serde_json::{json, Value};

pub const TOOLS: &[(&str, Handler)] = &[
    ("burner_worker_contract_create", worker_contract_create),
    ("burner_worker_contract_get", worker_contract_get),
    ("burner_receipt_record", receipt_record),
];

fn worker_contract_create(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let c = engine.create_worker_contract(input::<ContractInput>(args)?)?;
    Ok(json!({"id": c.id, "status": "active", "lease_expires_at": c.lease_expires_at}))
}

fn worker_contract_get(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    serde_json::to_value(engine.get_worker_contract(&str_arg(args, "id"))?)
        .map_err(|e| e.to_string())
}

fn receipt_record(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let r = engine.record_receipt(input::<ReceiptInput>(args)?)?;
    Ok(json!({
        "id": r.id,
        "status": format!("{:?}", r.status).to_lowercase(),
        "out_of_scope": r.out_of_scope_files.len(),
        "unconfirmed": r.unconfirmed_files.len(),
        "unclaimed": r.unclaimed_files.len(),
        "git_reconciled": r.observed_changed_files.is_some(),
    }))
}
