use super::GateId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingStatus {
    Open,
    Resolved,
    Escalated,
}

/// Review finding.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FindingRecord {
    pub id: String,
    pub gate: GateId,
    pub dedup_key: String,
    pub category: String,
    pub severity: String,
    pub confidence: String,
    pub evidence: Vec<String>,
    pub affected_resource: String,
    pub explanation: String,
    pub reproduction: String,
    pub recommended_resolution: String,
    pub status: FindingStatus,
    pub resolution_evidence: Vec<String>,
    pub review_round: u8,
    pub recorded_at: String,
    pub updated_at: String,
}

impl FindingRecord {
    pub fn is_blocking(&self) -> bool {
        self.status != FindingStatus::Resolved
            && matches!(self.severity.as_str(), "critical" | "high" | "blocker")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateEvaluation {
    pub gate: GateId,
    pub passed: bool,
    pub reasons: Vec<String>,
    pub notes: Vec<String>,
    pub control_plane_stale: bool,
    pub commit: String,
    pub evaluated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuardTelemetryEvent {
    pub guard_id: String,
    pub gate: Option<GateId>,
    pub blocked: bool,
    pub reason: String,
    pub timestamp: String,
}
