use super::norm;
use serde::{Deserialize, Serialize};

/// Knowledge-base promotion stages and terminal states.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KbStage {
    Candidate,
    Extracted,
    Classified,
    UnderReview,
    Approved,
    Published,
    PeriodicallyReviewed,
    Rejected,
    Archived,
    Superseded,
    Deprecated,
    Withdrawn,
}

impl KbStage {
    pub const ALL: [KbStage; 12] = [
        Self::Candidate,
        Self::Extracted,
        Self::Classified,
        Self::UnderReview,
        Self::Approved,
        Self::Published,
        Self::PeriodicallyReviewed,
        Self::Rejected,
        Self::Archived,
        Self::Superseded,
        Self::Deprecated,
        Self::Withdrawn,
    ];

    pub fn parse(s: &str) -> Option<Self> {
        let n = norm(s);
        Self::ALL.into_iter().find(|c| norm(&format!("{c:?}")) == n)
    }

    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Rejected | Self::Archived | Self::Superseded | Self::Deprecated | Self::Withdrawn
        )
    }

    /// Allowed transitions: one forward step, periodic re-review, or any non-terminal stage to a terminal state.
    pub fn can_transition_to(self, next: KbStage) -> bool {
        use KbStage::*;
        if self.is_terminal() {
            return false;
        }
        if next.is_terminal() {
            return true;
        }
        matches!(
            (self, next),
            (Candidate, Extracted)
                | (Extracted, Classified)
                | (Classified, UnderReview)
                | (UnderReview, Approved)
                | (Approved, Published)
                | (Published, PeriodicallyReviewed)
                | (PeriodicallyReviewed, PeriodicallyReviewed)
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KbStageChange {
    pub stage: KbStage,
    pub by: String,
    pub at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KbEntry {
    pub id: String,
    pub title: String,
    pub negative_knowledge: bool,
    pub ontology_class: String,
    pub provenance: String,
    pub applicability: String,
    pub stage: KbStage,
    pub version: u32,
    pub summary: String,
    pub blob_sha256: Option<String>,
    pub submitted_by: String,
    pub history: Vec<KbStageChange>,
    pub recorded_at: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kb_transitions() {
        assert!(KbStage::Candidate.can_transition_to(KbStage::Extracted));
        assert!(!KbStage::Candidate.can_transition_to(KbStage::Published));
        assert!(KbStage::UnderReview.can_transition_to(KbStage::Rejected));
        assert!(!KbStage::Withdrawn.can_transition_to(KbStage::Candidate));
    }
}
