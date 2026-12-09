use super::{norm, RevisionRef};
use serde::{Deserialize, Serialize};

/// Mandatory-approval categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalCategory {
    ProductionDeployment,
    DestructiveDatabaseOperation,
    IrreversibleDataDeletion,
    FinancialTransaction,
    CredentialAccessChange,
    SecurityPolicyException,
    ExternalPublication,
    ProjectDeclared,
}

/// Parallel to `ApprovalCategory::ALL`.
const APPROVAL_CATEGORY_NAMES: [&str; 8] = [
    "production_deployment",
    "destructive_database_operation",
    "irreversible_data_deletion",
    "financial_transaction",
    "credential_access_change",
    "security_policy_exception",
    "external_publication",
    "project_declared",
];

impl ApprovalCategory {
    pub const ALL: [ApprovalCategory; 8] = [
        Self::ProductionDeployment,
        Self::DestructiveDatabaseOperation,
        Self::IrreversibleDataDeletion,
        Self::FinancialTransaction,
        Self::CredentialAccessChange,
        Self::SecurityPolicyException,
        Self::ExternalPublication,
        Self::ProjectDeclared,
    ];

    pub fn as_str(self) -> &'static str {
        APPROVAL_CATEGORY_NAMES[self as usize]
    }

    pub fn parse(s: &str) -> Option<Self> {
        let n = norm(s);
        Self::ALL.into_iter().find(|c| norm(c.as_str()) == n)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalDecision {
    StagedForHumanExecution,
    Approved,
    Rejected,
    Expired,
}

/// The 13-field approval record, tied to an exact action and revision.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalRecord {
    pub id: String,
    pub category: ApprovalCategory,
    pub requester: String,
    pub approver: Option<String>,
    pub action: String,
    pub resource: String,
    pub environment: String,
    pub risk: String,
    pub impact: String,
    pub alternatives: String,
    pub reversibility: String,
    pub evidence: Vec<String>,
    pub decision: ApprovalDecision,
    pub timestamp: String,
    pub expiry: String,
    pub execution_result: String,
    pub revision: RevisionRef,
    pub staged_manifest_path: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_names_match_serde() {
        for category in ApprovalCategory::ALL {
            let json = serde_json::to_value(category).unwrap();
            assert_eq!(json.as_str(), Some(category.as_str()));
        }
    }
}
