use super::{
    norm, ApprovalRecord, ArtifactRecord, CheckRecord, CompletenessEntry, ControlPlaneCache,
    EvidenceRecord, FindingRecord, GateEvaluation, GateId, KbEntry, MaturityRecord, Phase,
    PolicyLayer, PracticeRecord, ReceiptRecord, RepoAuditStatement, TrackerConflict, TrackerLink,
    WorkerContract,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransitionMode {
    Forward,
    Rollback,
    RollForward,
    Complete,
}

impl TransitionMode {
    pub fn parse(s: &str) -> Option<Self> {
        match norm(s).as_str() {
            "forward" => Some(Self::Forward),
            "rollback" => Some(Self::Rollback),
            "rollforward" => Some(Self::RollForward),
            "complete" => Some(Self::Complete),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhaseTransition {
    pub from: Phase,
    pub to: Phase,
    pub mode: TransitionMode,
    pub reason: String,
    pub at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Assumption {
    pub id: String,
    pub text: String,
    pub phase: Phase,
    pub recorded_at: String,
}

pub const SCHEMA_VERSION: u32 = 2;

/// Root persisted state in `.burner/state.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BurnerState {
    pub schema_version: u32,
    pub change_id: String,
    pub title: String,
    pub current_phase: Phase,
    pub completed: bool,
    pub release_version: Option<String>,
    pub revision_counter: u64,
    pub assumptions: Vec<Assumption>,
    pub artifacts: BTreeMap<String, ArtifactRecord>,
    pub evidence: BTreeMap<String, EvidenceRecord>,
    pub checks: BTreeMap<String, CheckRecord>,
    pub approvals: BTreeMap<String, ApprovalRecord>,
    pub completeness: BTreeMap<String, CompletenessEntry>,
    pub repo_audit: BTreeMap<String, RepoAuditStatement>,
    pub kb_entries: BTreeMap<String, KbEntry>,
    pub maturity: BTreeMap<String, MaturityRecord>,
    pub tracker_links: BTreeMap<String, TrackerLink>,
    pub tracker_conflicts: Vec<TrackerConflict>,
    pub practices: BTreeMap<String, PracticeRecord>,
    pub worker_contracts: BTreeMap<String, WorkerContract>,
    pub receipts: BTreeMap<String, ReceiptRecord>,
    pub findings: BTreeMap<String, FindingRecord>,
    pub gate_evaluations: BTreeMap<String, GateEvaluation>,
    pub policy_layers: BTreeMap<String, PolicyLayer>,
    pub control_plane: ControlPlaneCache,
    pub transitions: Vec<PhaseTransition>,
    pub created_at: String,
    pub updated_at: String,
}

impl BurnerState {
    pub fn new(change_id: String, title: String, now: String) -> Self {
        let mut policy_layers = BTreeMap::new();
        policy_layers.insert("baseline".to_string(), PolicyLayer::baseline());
        Self {
            schema_version: SCHEMA_VERSION,
            change_id,
            title,
            current_phase: Phase::Discovery,
            completed: false,
            release_version: None,
            revision_counter: 0,
            assumptions: Vec::new(),
            artifacts: BTreeMap::new(),
            evidence: BTreeMap::new(),
            checks: BTreeMap::new(),
            approvals: BTreeMap::new(),
            completeness: BTreeMap::new(),
            repo_audit: BTreeMap::new(),
            kb_entries: BTreeMap::new(),
            maturity: BTreeMap::new(),
            tracker_links: BTreeMap::new(),
            tracker_conflicts: Vec::new(),
            practices: BTreeMap::new(),
            worker_contracts: BTreeMap::new(),
            receipts: BTreeMap::new(),
            findings: BTreeMap::new(),
            gate_evaluations: BTreeMap::new(),
            policy_layers,
            control_plane: ControlPlaneCache::default(),
            transitions: Vec::new(),
            created_at: now.clone(),
            updated_at: now,
        }
    }

    pub fn active_artifacts(&self, gate: GateId) -> impl Iterator<Item = &ArtifactRecord> {
        self.artifacts
            .values()
            .filter(move |a| a.gate == gate && a.superseded_by.is_none())
    }

    pub fn active_checks(&self, gate: GateId) -> impl Iterator<Item = &CheckRecord> {
        self.checks
            .values()
            .filter(move |c| c.gate == gate && c.superseded_by.is_none())
    }

    /// Returns whether `id` names any record in state.
    pub fn knows_id(&self, id: &str) -> bool {
        [
            self.artifacts.contains_key(id),
            self.evidence.contains_key(id),
            self.checks.contains_key(id),
            self.approvals.contains_key(id),
            self.completeness.contains_key(id),
            self.repo_audit.contains_key(id),
            self.kb_entries.contains_key(id),
            self.maturity.contains_key(id),
            self.tracker_links.contains_key(id),
            self.practices.contains_key(id),
            self.worker_contracts.contains_key(id),
            self.receipts.contains_key(id),
            self.findings.contains_key(id),
            self.assumptions.iter().any(|a| a.id == id),
        ]
        .contains(&true)
    }
}
