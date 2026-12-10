use super::norm;
use serde::{Deserialize, Serialize};

/// Coverage-ledger statuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CompletenessStatus {
    Covered,
    Partial,
    Missing,
    Inapplicable,
    Unknown,
    Unverified,
    Conflicted,
    Deferred,
    AcceptedRisk,
}

/// Parallel to `CompletenessStatus::ALL`.
const COMPLETENESS_STATUS_NAMES: [&str; 9] = [
    "covered",
    "partial",
    "missing",
    "inapplicable",
    "unknown",
    "unverified",
    "conflicted",
    "deferred",
    "accepted-risk",
];

impl CompletenessStatus {
    pub const ALL: [CompletenessStatus; 9] = [
        Self::Covered,
        Self::Partial,
        Self::Missing,
        Self::Inapplicable,
        Self::Unknown,
        Self::Unverified,
        Self::Conflicted,
        Self::Deferred,
        Self::AcceptedRisk,
    ];

    pub fn as_str(self) -> &'static str {
        COMPLETENESS_STATUS_NAMES[self as usize]
    }

    pub fn parse(s: &str) -> Option<Self> {
        let n = norm(s);
        Self::ALL.into_iter().find(|c| norm(c.as_str()) == n)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletenessEntry {
    pub id: String,
    pub item: String,
    pub dimension: String,
    pub status: CompletenessStatus,
    pub evidence_ids: Vec<String>,
    pub correctness_note: String,
    pub completeness_note: String,
    pub adequacy_note: String,
    pub reviewer: String,
    pub recorded_at: String,
}

/// Audit statement labels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditStatementLabel {
    ObservedFact,
    Inference,
    Recommendation,
    SuspectedFinding,
    VerifiedFinding,
    AcceptedExclusion,
}

/// Parallel to `AuditStatementLabel::ALL`.
const AUDIT_STATEMENT_LABEL_NAMES: [&str; 6] = [
    "observed_fact",
    "inference",
    "recommendation",
    "suspected_finding",
    "verified_finding",
    "accepted_exclusion",
];

impl AuditStatementLabel {
    pub const ALL: [AuditStatementLabel; 6] = [
        Self::ObservedFact,
        Self::Inference,
        Self::Recommendation,
        Self::SuspectedFinding,
        Self::VerifiedFinding,
        Self::AcceptedExclusion,
    ];

    pub fn as_str(self) -> &'static str {
        AUDIT_STATEMENT_LABEL_NAMES[self as usize]
    }

    pub fn parse(s: &str) -> Option<Self> {
        let n = norm(s);
        Self::ALL.into_iter().find(|c| norm(c.as_str()) == n)
    }

    pub fn requires_evidence(self) -> bool {
        matches!(
            self,
            Self::ObservedFact | Self::VerifiedFinding | Self::AcceptedExclusion
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoAuditStatement {
    pub id: String,
    pub label: AuditStatementLabel,
    pub statement: String,
    pub evidence_ref: Option<String>,
    pub recorded_at: String,
}

/// Capability maturity (0-5 per discipline).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaturityRecord {
    pub id: String,
    pub discipline: String,
    pub level: u8,
    pub evidence_ids: Vec<String>,
    pub recorded_at: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completeness_names_match_serde() {
        for status in CompletenessStatus::ALL {
            let json = serde_json::to_value(status).unwrap();
            assert_eq!(json.as_str(), Some(status.as_str()));
        }
    }

    #[test]
    fn audit_label_names_match_serde() {
        for label in AuditStatementLabel::ALL {
            let json = serde_json::to_value(label).unwrap();
            assert_eq!(json.as_str(), Some(label.as_str()));
        }
    }
}
