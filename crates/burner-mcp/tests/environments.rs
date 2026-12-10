mod common;

use burner_core::{GateId, Phase};
use common::{
    environment_record, fill_docs, satisfy_gate, satisfy_phase_and_advance, workspace, Client,
};
use serde_json::json;
use std::fs;
use std::path::Path;

#[test]
fn promotion_follows_the_environment_strategy() {
    let root = workspace("environments");
    let mut c = Client::start(&root);
    c.ok(
        "burner_init",
        json!({"change_id": "chg-env", "title": "Environments"}),
    );
    c.ok("burner_docs_scaffold", json!({}));
    fill_docs(&root);
    Phase::ALL[..6]
        .iter()
        .for_each(|&p| satisfy_phase_and_advance(&mut c, &root, p));
    satisfy_gate(&mut c, &root, GateId::G9);
    assert_eq!(reasons(&mut c, "G9"), "[]");

    let leak = environment_record(&root, "integration", "production", "automated");
    let err = c.fails("burner_practice_record", leak);
    assert!(
        err.contains("integration allows synthetic data only"),
        "{err}"
    );
    assert!(reasons(&mut c, "G10").contains("no integration environment record"));

    assert_blocked_by_drift_and_other_artifacts(&mut c, &root);
    let _ = fs::remove_dir_all(&root);
}

fn assert_blocked_by_drift_and_other_artifacts(c: &mut Client, root: &Path) {
    let mut drifted = environment_record(root, "development", "synthetic", "automated");
    drifted["payload"]["drift"] = json!("detected");
    drifted["payload"]["policies"]["network_isolated"] = json!(false);
    c.ok("burner_practice_record", drifted);
    let blocked = reasons(c, "G9");
    assert!(blocked.contains("drift detected"), "{blocked}");
    assert!(blocked.contains("network_isolated"), "{blocked}");

    let mut other = environment_record(root, "development", "synthetic", "automated");
    other["payload"]["artifact_digest"] = json!("0".repeat(64));
    c.ok("burner_practice_record", other);
    assert!(reasons(c, "G9").contains("different artifact"));
}

fn reasons(c: &mut Client, gate: &str) -> String {
    c.ok("burner_gate_evaluate", json!({"gate": gate}))["reasons"]["items"].to_string()
}
