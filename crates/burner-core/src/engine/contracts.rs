use super::{
    estimate_tokens, non_empty, BurnerEngine, Result, PROMPT_BUDGET_TOKENS, RECEIPT_BUDGET_TOKENS,
};
use crate::git;
use crate::model::*;
use crate::storage::{next_id, normalize_rel_path};
use crate::time::{parse_rfc3339, rfc3339, unix_now};
use serde::Deserialize;

pub const READONLY_ROLES: &[&str] = &[
    "burner-decider",
    "burner-planner",
    "burner-researcher",
    "burner-reviewer",
    "burner-verifier",
];
pub const WRITER_ROLES: &[&str] = &["burner-worker"];

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ContractInput {
    pub role: String,
    pub objective: String,
    pub owned_paths: Vec<String>,
    pub required_checks: Vec<String>,
    pub isolated_worktree: bool,
    pub lease_minutes: Option<u32>,
    pub parent_contract_id: Option<String>,
}

impl ContractInput {
    /// Normalized owned paths; readonly roles own none and writers own at least one.
    fn owned_paths(&self, readonly: bool) -> Result<Vec<String>> {
        let owned: Vec<String> = self
            .owned_paths
            .iter()
            .map(|p| normalize_rel_path(p.trim_end_matches("/**").trim_end_matches("/*")))
            .collect::<Result<_>>()?;
        if readonly && !owned.is_empty() {
            return Err(format!("{} is readonly and cannot own paths", self.role));
        }
        if !readonly && owned.is_empty() {
            return Err("writer contracts must own at least one path".into());
        }
        Ok(owned)
    }
}

/// Parallel writers may overlap active leases only when both use isolated worktrees.
fn refuse_overlap(state: &BurnerState, owned: &[String], isolated: bool) -> Result<()> {
    let now_secs = unix_now();
    let conflict = state
        .worker_contracts
        .values()
        .filter(|c| {
            c.status == ContractStatus::Active
                && !c.owned_paths.is_empty()
                && parse_rfc3339(&c.lease_expires_at).is_some_and(|t| t > now_secs)
        })
        .find(|other| {
            let overlap = owned
                .iter()
                .any(|p| git::path_is_owned(p, &other.owned_paths))
                || other
                    .owned_paths
                    .iter()
                    .any(|p| git::path_is_owned(p, owned));
            overlap && !(isolated && other.isolated_worktree)
        });
    match conflict {
        Some(other) => Err(format!(
            "owned paths overlap active contract {}; parallel writers need isolated worktrees",
            other.id
        )),
        None => Ok(()),
    }
}

impl BurnerEngine {
    pub fn create_worker_contract(&self, input: ContractInput) -> Result<WorkerContract> {
        if input.parent_contract_id.is_some() {
            self.guard("delegation_depth", None, "nested delegation refused");
            return Err("one delegation level only: workers never launch workers".into());
        }
        let readonly = READONLY_ROLES.contains(&input.role.as_str());
        if !readonly && !WRITER_ROLES.contains(&input.role.as_str()) {
            return Err(format!(
                "unknown role {}; expected one of {}, {}",
                input.role,
                READONLY_ROLES.join(", "),
                WRITER_ROLES.join(", ")
            ));
        }
        non_empty("objective", &input.objective)?;
        if estimate_tokens(&input.objective) > PROMPT_BUDGET_TOKENS as usize {
            return Err(format!("objective exceeds the {PROMPT_BUDGET_TOKENS}-token task prompt budget; reference artifact ids instead"));
        }
        let owned = input.owned_paths(readonly)?;
        let base_commit = self.head();
        self.mutate("worker_contract_create", |s, now| {
            if !readonly {
                refuse_overlap(s, &owned, input.isolated_worktree)?;
            }
            let id = next_id("wc", s.worker_contracts.len());
            let lease = input.lease_minutes.unwrap_or(120).clamp(5, 24 * 60) as i64;
            let rec = WorkerContract {
                id: id.clone(),
                role: input.role.clone(),
                objective: input.objective.clone(),
                owned_paths: owned.clone(),
                required_checks: input.required_checks.clone(),
                isolated_worktree: input.isolated_worktree,
                prompt_budget_tokens: PROMPT_BUDGET_TOKENS,
                receipt_budget_tokens: RECEIPT_BUDGET_TOKENS,
                base_commit,
                lease_expires_at: rfc3339(unix_now() + lease * 60),
                status: ContractStatus::Active,
                created_at: now.into(),
            };
            s.worker_contracts.insert(id.clone(), rec.clone());
            Ok((rec, format!("Worker contract {id} for {}", input.role)))
        })
    }

    pub fn get_worker_contract(&self, id: &str) -> Result<WorkerContract> {
        self.state()?
            .worker_contracts
            .get(id)
            .cloned()
            .ok_or_else(|| format!("worker contract not found: {id}"))
    }
}
