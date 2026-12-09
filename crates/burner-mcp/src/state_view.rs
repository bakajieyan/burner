use burner_core::{BurnerState, GateId};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;

type SectionItems = fn(&BurnerState) -> Vec<Value>;

const SECTIONS: &[(&str, SectionItems)] = &[
    ("artifacts", |s| values(s.artifacts.values())),
    ("evidence", |s| values(s.evidence.values())),
    ("checks", |s| values(s.checks.values())),
    ("approvals", |s| values(s.approvals.values())),
    ("completeness", |s| values(s.completeness.values())),
    ("repo_audit", |s| values(s.repo_audit.values())),
    ("kb_entries", |s| values(s.kb_entries.values())),
    ("maturity", |s| values(s.maturity.values())),
    ("tracker_links", |s| values(s.tracker_links.values())),
    ("practices", |s| values(s.practices.values())),
    ("worker_contracts", |s| values(s.worker_contracts.values())),
    ("receipts", |s| values(s.receipts.values())),
    ("findings", |s| values(s.findings.values())),
    ("gate_evaluations", |s| values(s.gate_evaluations.values())),
    ("policy_layers", |s| values(s.policy_layers.values())),
    ("assumptions", |s| values(s.assumptions.iter())),
    ("transitions", |s| values(s.transitions.iter())),
    ("tracker_conflicts", |s| values(s.tracker_conflicts.iter())),
];

fn values<'a, T: Serialize + 'a>(items: impl Iterator<Item = &'a T>) -> Vec<Value> {
    items.filter_map(|v| serde_json::to_value(v).ok()).collect()
}

pub fn section_items(s: &BurnerState, section: &str) -> Result<Vec<Value>, String> {
    SECTIONS
        .iter()
        .find(|(name, _)| *name == section)
        .map(|(_, items)| items(s))
        .ok_or_else(|| format!("unknown section {section}"))
}

pub fn state_summary(s: &BurnerState) -> Value {
    let gates: BTreeMap<&str, &str> = GateId::ALL
        .iter()
        .map(|g| {
            let status = match s.gate_evaluations.get(g.as_str()) {
                Some(e) if e.passed => "passed",
                Some(_) => "blocked",
                None => "not_evaluated",
            };
            (g.as_str(), status)
        })
        .collect();
    json!({
        "change_id": s.change_id,
        "title": s.title,
        "phase": {"number": s.current_phase.number(), "name": s.current_phase.name()},
        "completed": s.completed,
        "release_version": s.release_version,
        "revision": s.revision_counter,
        "gates": gates,
        "counts": {
            "artifacts": s.artifacts.values().filter(|a| a.superseded_by.is_none()).count(),
            "evidence": s.evidence.len(),
            "checks": s.checks.values().filter(|c| c.superseded_by.is_none()).count(),
            "approvals_staged": s.approvals.values().filter(|a| a.decision == burner_core::ApprovalDecision::StagedForHumanExecution).count(),
            "findings_open": s.findings.values().filter(|f| f.status != burner_core::FindingStatus::Resolved).count(),
            "completeness": s.completeness.len(),
            "assumptions": s.assumptions.len(),
            "contracts_active": s.worker_contracts.values().filter(|c| c.status == burner_core::ContractStatus::Active).count(),
        },
        "control_plane": {"configured": s.control_plane.configured, "stale": burner_core::engine::control_plane_stale(s)},
    })
}
