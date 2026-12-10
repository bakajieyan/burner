mod common;

use burner_core::{GateId, Phase};
use common::{fill_docs, satisfy_phase_and_advance, workspace, write, Client};
use serde_json::json;
use std::fs;
use std::path::Path;

#[test]
fn skipped_checks_never_pass_and_tampering_is_detected() {
    let root = workspace("skip");
    let mut c = Client::start(&root);
    c.ok(
        "burner_init",
        json!({"change_id": "chg-skip", "title": "Skip"}),
    );
    for phase in [
        Phase::Discovery,
        Phase::DomainDrivenDesign,
        Phase::FormalSpecification,
    ] {
        satisfy_phase_and_advance(&mut c, &root, phase);
    }
    for kind in GateId::G3.required_artifact_kinds() {
        write(&root, &format!("chg-skip/g3/{kind}.txt"), kind);
        c.ok(
            "burner_artifact_register",
            json!({"path": format!("chg-skip/g3/{kind}.txt"), "kind": kind}),
        );
    }
    fill_docs(&root);
    assert_only_executed_passing_checks_pass(&mut c);
    assert_tampering_detected(&mut c, &root);
    assert_unsafe_artifacts_refused(&mut c, &root);

    let guards = c.ok("burner_guard_report", json!({}));
    assert!(guards["total"].as_u64().unwrap() >= 3);
    let _ = fs::remove_dir_all(&root);
}

fn assert_only_executed_passing_checks_pass(c: &mut Client) {
    for state in [
        "not_executed",
        "unavailable",
        "not_configured",
        "not_discovered",
        "waived",
        "expired",
        "blocked",
        "running",
    ] {
        c.ok(
            "burner_check_record",
            json!({"gate": "G3", "name": "unit", "state": state, "summary": "x"}),
        );
        let ev = c.ok("burner_gate_evaluate", json!({"gate": "G3"}));
        assert_eq!(ev["passed"], false, "{state} must never pass");
    }
    c.fails(
        "burner_check_record",
        json!({"gate": "G3", "name": "unit", "state": "passed"}),
    );
    c.ok("burner_check_record", json!({"gate": "G3", "name": "unit", "state": "failed", "timed_out": true, "summary": "mutation timeout", "command": "cargo mutants"}));
    let ev = c.ok("burner_gate_evaluate", json!({"gate": "G3"}));
    assert!(
        ev["reasons"]["items"].to_string().contains("inconclusive"),
        "{ev}"
    );
    c.ok(
        "burner_check_record",
        json!({"gate": "G3", "name": "unit", "state": "passed", "command": "cargo test"}),
    );
    assert_eq!(
        c.ok("burner_gate_evaluate", json!({"gate": "G3"}))["passed"],
        true
    );
}

fn assert_tampering_detected(c: &mut Client, root: &Path) {
    write(root, "chg-skip/g3/commits.txt", "tampered");
    let ev = c.ok("burner_gate_evaluate", json!({"gate": "G3"}));
    assert!(
        ev["reasons"]["items"]
            .to_string()
            .contains("digest mismatch"),
        "{ev}"
    );
}

fn assert_unsafe_artifacts_refused(c: &mut Client, root: &Path) {
    c.fails(
        "burner_artifact_register",
        json!({"path": "../outside.md", "kind": "requirements"}),
    );
    write(root, ".env", "TOKEN=1");
    let err = c.fails(
        "burner_artifact_register",
        json!({"path": ".env", "kind": "requirements"}),
    );
    assert!(err.contains("secret"), "{err}");
    write(root, "docs/product/extra.md", "# no label\n");
    let err = c.fails(
        "burner_artifact_register",
        json!({"path": "docs/product/extra.md", "kind": "requirements"}),
    );
    assert!(err.contains("Lifecycle status"), "{err}");
    write(root, "other-slug/extra.md", "# wrong slug\n");
    let err = c.fails(
        "burner_artifact_register",
        json!({"path": "other-slug/extra.md", "kind": "requirements"}),
    );
    assert!(
        err.contains("all artifacts must live under chg-skip/"),
        "{err}"
    );
}
