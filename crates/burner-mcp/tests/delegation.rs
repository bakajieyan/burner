mod common;

use common::{workspace, Client};
use serde_json::json;
use std::fs;

const EXPLANATION: &str = "The parser accepts unterminated string literals and silently consumes the rest of the file, which hides syntax errors from users entirely.";

#[test]
fn delegation_contracts_budgets_and_no_echo() {
    let root = workspace("delegation");
    let mut c = Client::start(&root);
    c.ok(
        "burner_init",
        json!({"change_id": "chg-del", "title": "Delegation"}),
    );
    let w1 = create_worker_contract(&mut c);
    let fid = record_escalated_finding(&mut c);
    assert_receipt_rules(&mut c, &w1, &fid);
    assert_delegation_guards_recorded(&mut c);
    let page = c.ok(
        "burner_state_get",
        json!({"section": "findings", "fields": ["id", "status"], "limit": 1}),
    );
    assert_eq!(page["total"], 1);
    assert_eq!(page["items"][0].as_object().unwrap().len(), 2);
    let _ = fs::remove_dir_all(&root);
}

/// Exercises the contract refusals and returns the id of the one valid contract.
fn create_worker_contract(c: &mut Client) -> String {
    let err = c.fails("burner_worker_contract_create", json!({"role": "burner-worker", "objective": "x", "owned_paths": ["src/**"], "parent_contract_id": "wc-0001"}));
    assert!(err.contains("one delegation level"), "{err}");
    c.fails(
        "burner_worker_contract_create",
        json!({"role": "burner-reviewer", "objective": "review", "owned_paths": ["src"]}),
    );
    c.fails(
        "burner_worker_contract_create",
        json!({"role": "burner-worker", "objective": "word ".repeat(500)}),
    );
    let w1 = c.ok("burner_worker_contract_create", json!({"role": "burner-worker", "objective": "implement parser", "owned_paths": ["src/parser/**"], "required_checks": ["unit"]}));
    let err = c.fails("burner_worker_contract_create", json!({"role": "burner-worker", "objective": "touch parser", "owned_paths": ["src/parser/lexer.rs"]}));
    assert!(err.contains("isolated worktrees"), "{err}");
    let w1 = w1["id"].as_str().unwrap().to_string();
    let contract = c.ok("burner_worker_contract_get", json!({"id": w1}));
    assert_eq!(contract["prompt_budget_tokens"], 500);
    assert_eq!(contract["receipt_budget_tokens"], 300);
    w1
}

fn record_escalated_finding(c: &mut Client) -> String {
    let f = c.ok(
        "burner_finding_record",
        json!({"gate": "G4", "dedup_key": "parser-unterminated", "category": "correctness", "severity": "high", "confidence": "high",
               "affected_resource": "src/parser/lexer.rs", "explanation": EXPLANATION, "reproduction": "parse '\"abc'", "recommended_resolution": "error on EOF"}),
    );
    let fid = f["id"].as_str().unwrap().to_string();
    let dup = c.ok("burner_finding_record", json!({"gate": "G4", "dedup_key": "parser-unterminated", "severity": "high", "review_round": 9}));
    assert_eq!(dup["id"], fid.as_str());
    assert_eq!(dup["status"], "escalated");
    fid
}

fn assert_receipt_rules(c: &mut Client, w1: &str, fid: &str) {
    let err = c.fails("burner_receipt_record", json!({"contract_id": w1, "outcome": "done", "notes": format!("Review failed: {EXPLANATION}")}));
    assert!(err.contains(fid), "{err}");
    c.fails(
        "burner_receipt_record",
        json!({"contract_id": w1, "outcome": "done", "notes": "n ".repeat(700)}),
    );
    let r = c.ok(
        "burner_receipt_record",
        json!({"contract_id": w1, "outcome": "Independent review result: Failed", "referenced_ids": [fid], "changed_files": ["src/parser/lexer.rs", "README.md"], "checks_not_run": ["unit"]}),
    );
    assert_eq!(r["status"], "discrepant");
    assert_eq!(r["out_of_scope"], 1);
}

fn assert_delegation_guards_recorded(c: &mut Client) {
    let guards = c.ok("burner_guard_report", json!({}));
    for g in [
        "delegation_depth",
        "no_duplicate_echo",
        "receipt_budget",
        "review_convergence",
        "receipt_reconciliation",
    ] {
        assert!(
            guards["by_guard"][g].as_u64().unwrap_or(0) >= 1,
            "guard {g} not recorded: {guards}"
        );
    }
}
