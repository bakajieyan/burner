mod common;

use burner_core::{GateId, Phase};
use common::{fill_docs, satisfy_gate, satisfy_phase_and_advance, workspace, Client};
use serde_json::json;
use std::fs;
use std::path::Path;

#[test]
fn walks_all_eleven_phases_strictly() {
    let root = workspace("walk");
    let mut c = Client::start(&root);
    assert_core_tools_listed(&mut c);

    c.ok(
        "burner_init",
        json!({"change_id": "chg-walk", "title": "Walk", "assumptions": ["single service"]}),
    );
    let next = c.ok("burner_next", json!({}));
    assert_eq!(next["phase"], 1);
    assert_eq!(next["skill"], "burner-phase-discovery-spec");
    assert_eq!(next["ready_to_advance"], false);

    let err = c.fails("burner_phase_transition", json!({}));
    assert!(err.contains("missing artifact kind requirements"), "{err}");
    let err = c.fails("burner_phase_transition", json!({"target_phase": 3}));
    assert!(err.contains("strict sequential"), "{err}");

    let scaffold = c.ok("burner_docs_scaffold", json!({}));
    assert!(scaffold["created"].as_u64().unwrap() > 70);
    assert_eq!(c.ok("burner_docs_validate", json!({}))["valid"], false);
    fill_docs(&root);
    assert_eq!(c.ok("burner_docs_validate", json!({}))["valid"], true);

    let mut passed_gates: Vec<GateId> = Vec::new();
    for phase in Phase::ALL {
        complete_phase(&mut c, &root, phase, &mut passed_gates);
    }
    let state = c.ok("burner_state_get", json!({}));
    assert_eq!(state["completed"], true);
    assert_eq!(state["phase"]["number"], 11);
    assert_eq!(state["counts"]["approvals_approved"], 1);
    let audit = c.ok("burner_audit_tail", json!({"limit": 5}));
    assert_eq!(audit["chain_valid"], true);
    let err = c.fails("burner_phase_transition", json!({}));
    assert!(err.contains("complete"), "{err}");
    assert!(c.max_summary_chars > 0);
    let _ = fs::remove_dir_all(&root);
}

fn assert_core_tools_listed(c: &mut Client) {
    let tools = c.rpc("tools/list", json!({}));
    let names: Vec<&str> = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert!(names.len() >= 30);
    assert!(names.contains(&"burner_next") && names.contains(&"burner_gate_evaluate"));
}

/// Passes each gate of the phase (satisfying it the first time it appears), then advances.
fn complete_phase(c: &mut Client, root: &Path, phase: Phase, passed_gates: &mut Vec<GateId>) {
    for &gate in phase.required_gates() {
        pass_gate(c, root, gate, passed_gates);
    }
    let mode = if phase == Phase::MaintenanceAndImprovement {
        "complete"
    } else {
        "forward"
    };
    c.ok("burner_phase_transition", json!({"mode": mode}));
}

fn pass_gate(c: &mut Client, root: &Path, gate: GateId, passed_gates: &mut Vec<GateId>) {
    if !passed_gates.contains(&gate) {
        satisfy_gate(c, root, gate);
        passed_gates.push(gate);
    }
    let ev = c.ok("burner_gate_evaluate", json!({"gate": gate.as_str()}));
    assert_eq!(ev["passed"], true, "{} blocked: {ev}", gate.as_str());
}

#[test]
fn rollback_invalidates_later_evidence() {
    let root = workspace("rollback");
    let mut c = Client::start(&root);
    c.ok(
        "burner_init",
        json!({"change_id": "chg-rb", "title": "Rollback"}),
    );
    for phase in [Phase::Discovery, Phase::DomainDrivenDesign] {
        satisfy_phase_and_advance(&mut c, &root, phase);
    }
    c.fails(
        "burner_phase_transition",
        json!({"mode": "rollback", "target_phase": 2}),
    );
    let r = c.ok(
        "burner_phase_transition",
        json!({"mode": "rollback", "target_phase": 2, "reason": "domain invariant was wrong"}),
    );
    assert_eq!(r["id"], 2);
    let err = c.fails("burner_phase_transition", json!({}));
    assert!(err.contains("missing artifact kind domain-model"), "{err}");
    c.fails(
        "burner_phase_transition",
        json!({"mode": "roll_forward", "reason": "x"}),
    );
    let _ = fs::remove_dir_all(&root);
}
