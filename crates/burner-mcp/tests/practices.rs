mod common;

use common::{workspace, write, Client};
use serde_json::json;
use std::fs;
use std::path::Path;

#[test]
fn practices_policy_and_tracker_rules() {
    let root = workspace("practices");
    let mut c = Client::start(&root);
    c.ok(
        "burner_init",
        json!({"change_id": "chg-pr", "title": "Practices"}),
    );
    assert_practice_rules(&mut c);
    assert_policy_merge_tightens_only(&mut c);
    let art = assert_tracker_rules(&mut c, &root);
    assert_evidence_requirements(&mut c, &art);
    assert_kb_review_flow(&mut c);
    let sync = c.ok("burner_control_plane_sync", json!({}));
    assert_eq!(sync["mode"], "local");
    let _ = fs::remove_dir_all(&root);
}

fn assert_practice_rules(c: &mut Client) {
    let err = c.fails(
        "burner_practice_record",
        json!({"practice": "chaos-experiment", "summary": "chaos", "payload": {"hypothesis": "h"}}),
    );
    assert!(err.contains("blast_radius"), "{err}");
    c.ok(
        "burner_practice_record",
        json!({"practice": "slo", "summary": "api slo", "payload": {"service": "api", "sli": "availability", "objective": "99.9%", "window": "30d", "alert_threshold": "2x burn", "error_budget_remaining": 0.0}}),
    );
    let ev = c.ok("burner_gate_evaluate", json!({"gate": "G13"}));
    assert!(
        ev["reasons"]["items"]
            .to_string()
            .contains("error budget exhausted"),
        "{ev}"
    );
}

fn assert_policy_merge_tightens_only(c: &mut Client) {
    let set = c.ok("burner_policy_layer_set", json!({"kind": "project", "layer": {"require_all_gates": false, "min_review_depth": 2, "max_review_rounds": 2}}));
    assert_eq!(set["conflicts"].as_array().unwrap().len(), 1);
    let eff = c.ok("burner_policy_effective", json!({}));
    assert_eq!(eff["require_all_gates"], true);
    assert_eq!(eff["min_review_depth"], 2);
    let relax = c.ok(
        "burner_policy_layer_set",
        json!({"kind": "project", "layer": {"min_review_depth": 0}}),
    );
    assert_eq!(relax["conflicts"].as_array().unwrap().len(), 1);
    c.fails(
        "burner_policy_layer_set",
        json!({"kind": "baseline", "layer": {}}),
    );
}

/// Exercises tracker intake and sync rules; returns the registered requirements artifact id.
fn assert_tracker_rules(c: &mut Client, root: &Path) -> String {
    let link = c.ok(
        "burner_tracker_link",
        json!({"tracker": "linear", "external_id": "ENG-1"}),
    );
    let link = link["id"].as_str().unwrap().to_string();
    let intake = c.ok("burner_tracker_intake", json!({"link_id": link, "fields": {"priority": "P1", "status": "Done", "gate": "G14 passed"}}));
    assert_eq!(intake["accepted"], 1);
    assert_eq!(intake["conflicts"], 2);
    c.fails(
        "burner_tracker_sync",
        json!({"link_id": link, "artifact_id": "art-0001", "summary": "x"}),
    );
    write(root, "chg-pr/req.md", "# r\n");
    let art = c.ok(
        "burner_artifact_register",
        json!({"path": "chg-pr/req.md", "kind": "requirements"}),
    );
    let art = art["id"].as_str().unwrap().to_string();
    let first = c.ok(
        "burner_tracker_sync",
        json!({"link_id": link, "artifact_id": art, "revision": "r1", "summary": "G0 ready"}),
    );
    assert_eq!(first["status"], "queued");
    let again = c.ok(
        "burner_tracker_sync",
        json!({"link_id": link, "artifact_id": art, "revision": "r1", "summary": "G0 ready"}),
    );
    assert_eq!(again["status"], "duplicate");
    c.fails(
        "burner_tracker_sync",
        json!({"link_id": link, "artifact_id": art, "summary": "log ".repeat(200)}),
    );
    art
}

fn assert_evidence_requirements(c: &mut Client, art: &str) {
    c.fails(
        "burner_maturity_record",
        json!({"discipline": "testing", "level": 3, "evidence_ids": [art]}),
    );
    c.ok(
        "burner_maturity_record",
        json!({"discipline": "testing", "level": 2, "evidence_ids": [art]}),
    );
    c.fails(
        "burner_completeness_assess",
        json!({"item": "auth", "status": "covered"}),
    );
    c.ok(
        "burner_completeness_assess",
        json!({"item": "auth", "status": "unknown"}),
    );
    c.fails("burner_release_set", json!({"version": "1.0"}));
}

fn assert_kb_review_flow(c: &mut Client) {
    let kb = c.ok("burner_kb_submit", json!({"title": "Avoid X", "negative_knowledge": true, "provenance": "postmortem PM-1", "submitted_by": "alice", "ontology_class": "anti-pattern"}));
    let kb = kb["id"].as_str().unwrap().to_string();
    c.fails(
        "burner_kb_advance",
        json!({"id": kb, "to": "Published", "by": "alice"}),
    );
    for stage in ["Extracted", "Classified", "UnderReview"] {
        c.ok(
            "burner_kb_advance",
            json!({"id": kb, "to": stage, "by": "alice"}),
        );
    }
    c.fails(
        "burner_kb_advance",
        json!({"id": kb, "to": "Approved", "by": "alice"}),
    );
    c.ok(
        "burner_kb_advance",
        json!({"id": kb, "to": "Approved", "by": "bob"}),
    );
}
