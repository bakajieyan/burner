mod approvals;
mod artifacts;
mod checks;
mod completeness;
mod contracts;
mod control_plane;
mod diagnostics;
mod environment_gates;
mod findings;
mod gates;
mod knowledge;
mod lifecycle;
mod policy;
mod practice;
mod receipts;
mod release;
mod release_gates;
mod trackers;
mod transitions;

use crate::audit::{append_audit_entry, redact_secrets};
use crate::git;
use crate::model::{GateId, GuardTelemetryEvent};
use crate::storage::BurnerStorage;
use crate::time::now_rfc3339;
use std::path::PathBuf;

pub use crate::conventions::{is_conventional_branch, is_conventional_commit};
pub use approvals::ApprovalInput;
pub use checks::CheckInput;
pub use completeness::CompletenessInput;
pub use contracts::{ContractInput, READONLY_ROLES, WRITER_ROLES};
pub use control_plane::SyncOutcome;
pub use findings::FindingInput;
pub use knowledge::KbSubmitInput;
pub use policy::{
    active_kill_switches, control_plane_stale, effective_policy, merge_policy,
    MAX_REVIEW_ROUNDS_CEILING,
};
pub use receipts::{duplicate_echo, ReceiptInput};
pub use release::{parse_semver, Semver};
pub use transitions::{GateBrief, NextStep};

pub type Result<T> = std::result::Result<T, String>;

/// Approximate token count used for every budget (4 characters per token).
pub fn estimate_tokens(text: &str) -> usize {
    text.chars().count().div_ceil(4)
}

pub const PROMPT_BUDGET_TOKENS: u32 = 500;
pub const RECEIPT_BUDGET_TOKENS: u32 = 300;
pub const TRACKER_STATUS_TOKENS: usize = 150;

fn e(err: impl std::fmt::Display) -> String {
    err.to_string()
}

fn non_empty(field: &str, value: &str) -> Result<()> {
    if value.trim().is_empty() {
        Err(format!("{field} must not be empty"))
    } else {
        Ok(())
    }
}

fn require_known<'a>(
    ids: impl IntoIterator<Item = &'a String>,
    known: impl Fn(&str) -> bool,
    what: &str,
) -> Result<()> {
    match ids.into_iter().find(|id| !known(id)) {
        Some(id) => Err(format!("unknown {what} id {id}")),
        None => Ok(()),
    }
}

pub struct BurnerEngine {
    pub storage: BurnerStorage,
    pub control_plane_url: Option<String>,
    pub pinned_key: Option<String>,
    pub project: String,
}

impl BurnerEngine {
    pub fn new(workspace_root: PathBuf) -> Self {
        let project = workspace_root
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "workspace".into());
        Self {
            storage: BurnerStorage::new(workspace_root),
            control_plane_url: None,
            pinned_key: None,
            project,
        }
    }

    /// Reads `BURNER_CONTROL_PLANE_URL`, `BURNER_CP_PINNED_KEY` and `BURNER_PROJECT`.
    pub fn from_env(workspace_root: PathBuf) -> Self {
        let mut engine = Self::new(workspace_root);
        let var = |k: &str| {
            std::env::var(k)
                .ok()
                .filter(|v| !v.trim().is_empty() && !v.contains("${"))
        };
        engine.control_plane_url =
            var("BURNER_CONTROL_PLANE_URL").map(|u| u.trim_end_matches('/').to_string());
        engine.pinned_key = var("BURNER_CP_PINNED_KEY");
        if let Some(p) = var("BURNER_PROJECT") {
            engine.project = p;
        }
        engine
    }

    fn root(&self) -> &std::path::Path {
        &self.storage.workspace_root
    }

    fn head(&self) -> String {
        git::head(self.root())
    }

    fn guard(&self, guard_id: &str, gate: Option<GateId>, reason: &str) {
        let _ = self.storage.append_guard_event(&GuardTelemetryEvent {
            guard_id: guard_id.into(),
            gate,
            blocked: true,
            reason: reason.into(),
            timestamp: now_rfc3339(),
        });
    }

    fn audit(&self, now: &str, event: &str, summary: &str) -> Result<()> {
        append_audit_entry(&self.storage.audit_path(), now.to_string(), event, summary)
            .map(|_| ())
            .map_err(e)
    }

    /// Stores non-empty text as a redacted blob and returns its digest.
    fn redacted_blob(&self, text: Option<&str>) -> Result<Option<String>> {
        text.filter(|t| !t.is_empty())
            .map(|t| {
                self.storage
                    .write_blob(redact_secrets(t).as_bytes())
                    .map_err(e)
            })
            .transpose()
    }
}
