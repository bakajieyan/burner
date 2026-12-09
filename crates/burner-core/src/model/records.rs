use super::{norm, DocLifecycleStatus, GateId, Phase};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RevisionRef {
    pub commit: String,
    #[serde(default)]
    pub artifact_digest: Option<String>,
    #[serde(default)]
    pub migration_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactRecord {
    pub id: String,
    pub path: String,
    pub kind: String,
    pub phase: Phase,
    pub gate: GateId,
    pub sha256: String,
    pub size_bytes: u64,
    pub doc_status: Option<DocLifecycleStatus>,
    pub commit: String,
    pub registered_at: String,
    #[serde(default)]
    pub superseded_by: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceRecord {
    pub id: String,
    pub gate: GateId,
    pub kind: String,
    pub summary: String,
    pub artifact_ids: Vec<String>,
    #[serde(default)]
    pub check_ids: Vec<String>,
    pub payload_blob_sha256: Option<String>,
    pub recorded_at: String,
}

/// The 12 check states. Only `Passed` is a pass; skipped, unavailable, unconfigured
/// or non-executed checks never satisfy a gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckState {
    NotApplicable,
    NotDiscovered,
    Unavailable,
    NotConfigured,
    NotExecuted,
    Running,
    Passed,
    Failed,
    Inconclusive,
    Blocked,
    Waived,
    Expired,
}

/// Parallel to `CheckState::ALL`.
const CHECK_STATE_NAMES: [&str; 12] = [
    "not_applicable",
    "not_discovered",
    "unavailable",
    "not_configured",
    "not_executed",
    "running",
    "passed",
    "failed",
    "inconclusive",
    "blocked",
    "waived",
    "expired",
];

impl CheckState {
    pub const ALL: [CheckState; 12] = [
        Self::NotApplicable,
        Self::NotDiscovered,
        Self::Unavailable,
        Self::NotConfigured,
        Self::NotExecuted,
        Self::Running,
        Self::Passed,
        Self::Failed,
        Self::Inconclusive,
        Self::Blocked,
        Self::Waived,
        Self::Expired,
    ];

    pub fn as_str(self) -> &'static str {
        CHECK_STATE_NAMES[self as usize]
    }

    pub fn parse(s: &str) -> Option<Self> {
        let n = norm(s);
        Self::ALL.into_iter().find(|c| norm(c.as_str()) == n)
    }

    pub fn is_passing(self) -> bool {
        matches!(self, Self::Passed)
    }
}

/// Flaky tests are quarantined with an owner and an expiry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quarantine {
    pub owner: String,
    pub expires_at: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckRecord {
    pub id: String,
    pub gate: GateId,
    pub name: String,
    pub profile: String,
    pub state: CheckState,
    pub command: Option<String>,
    pub summary: String,
    pub output_blob_sha256: Option<String>,
    #[serde(default)]
    pub quarantine: Option<Quarantine>,
    pub recorded_at: String,
    #[serde(default)]
    pub superseded_by: Option<String>,
}

/// Engineering-practice records validated by `crate::practices`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PracticeRecord {
    pub id: String,
    #[serde(alias = "section")]
    pub practice: String,
    pub kind: String,
    pub summary: String,
    pub payload: serde_json::Value,
    pub recorded_at: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_passed_is_passing() {
        assert_eq!(CheckState::ALL.iter().filter(|c| c.is_passing()).count(), 1);
        assert_eq!(
            CheckState::parse("NotExecuted"),
            Some(CheckState::NotExecuted)
        );
        assert_eq!(
            CheckState::parse("not-applicable"),
            Some(CheckState::NotApplicable)
        );
    }

    #[test]
    fn check_state_names_match_serde() {
        for state in CheckState::ALL {
            let json = serde_json::to_value(state).unwrap();
            assert_eq!(json.as_str(), Some(state.as_str()));
        }
    }
}
