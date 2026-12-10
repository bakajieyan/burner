use super::norm;
use serde::{Deserialize, Serialize};

/// Lifecycle labels every document must carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DocLifecycleStatus {
    CurrentImplementation,
    ApprovedArchitecture,
    ProposedFutureArchitecture,
    ExperimentalBehavior,
    DeprecatedBehavior,
}

/// Parallel to `DocLifecycleStatus::ALL`.
const DOC_STATUS_LABELS: [&str; 5] = [
    "current implementation",
    "approved architecture",
    "proposed future architecture",
    "experimental behavior",
    "deprecated behavior",
];

impl DocLifecycleStatus {
    pub const ALL: [DocLifecycleStatus; 5] = [
        Self::CurrentImplementation,
        Self::ApprovedArchitecture,
        Self::ProposedFutureArchitecture,
        Self::ExperimentalBehavior,
        Self::DeprecatedBehavior,
    ];

    pub fn label(self) -> &'static str {
        DOC_STATUS_LABELS[self as usize]
    }

    pub fn parse(s: &str) -> Option<Self> {
        let n = norm(s);
        Self::ALL.into_iter().find(|l| norm(l.label()) == n)
    }

    /// Finds a `Lifecycle status:` line in a document.
    pub fn detect(text: &str) -> Option<Self> {
        text.lines().take(60).find_map(Self::parse_status_line)
    }

    fn parse_status_line(line: &str) -> Option<Self> {
        let trimmed = line
            .trim()
            .trim_start_matches(['>', '*', '-', '#', '_', ' '])
            .to_ascii_lowercase();
        let rest = trimmed
            .strip_prefix("lifecycle status:")
            .or_else(|| trimmed.strip_prefix("lifecycle_status:"))
            .or_else(|| trimmed.strip_prefix("lifecycle status**:"))?;
        let value = rest.trim().trim_matches(['*', '_', '`', '"', '\'', ' ']);
        Self::parse(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_doc_labels() {
        let text = "# Title\n\n> **Lifecycle status:** current implementation\n";
        assert_eq!(
            DocLifecycleStatus::detect(text),
            Some(DocLifecycleStatus::CurrentImplementation)
        );
        assert_eq!(DocLifecycleStatus::detect("Status: Draft"), None);
    }

    #[test]
    fn labels_round_trip() {
        for status in DocLifecycleStatus::ALL {
            assert_eq!(DocLifecycleStatus::parse(status.label()), Some(status));
        }
        assert_eq!(
            DocLifecycleStatus::DeprecatedBehavior.label(),
            "deprecated behavior"
        );
    }
}
