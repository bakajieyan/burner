use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContractStatus {
    Active,
    Completed,
    Discrepant,
    LeaseExpired,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerContract {
    pub id: String,
    pub role: String,
    pub objective: String,
    pub owned_paths: Vec<String>,
    pub required_checks: Vec<String>,
    pub isolated_worktree: bool,
    pub prompt_budget_tokens: u32,
    pub receipt_budget_tokens: u32,
    pub base_commit: String,
    pub lease_expires_at: String,
    pub status: ContractStatus,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReceiptRecord {
    pub id: String,
    pub contract_id: String,
    pub outcome: String,
    pub changed_files: Vec<String>,
    pub observed_changed_files: Option<Vec<String>>,
    pub out_of_scope_files: Vec<String>,
    pub unconfirmed_files: Vec<String>,
    #[serde(default)]
    pub unclaimed_files: Vec<String>,
    pub referenced_ids: Vec<String>,
    pub checks_run: Vec<String>,
    pub checks_not_run: Vec<String>,
    pub notes: String,
    pub status: ContractStatus,
    pub recorded_at: String,
}
