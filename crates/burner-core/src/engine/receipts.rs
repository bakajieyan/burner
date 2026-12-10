use super::{
    estimate_tokens, non_empty, require_known, BurnerEngine, Result, READONLY_ROLES,
    RECEIPT_BUDGET_TOKENS,
};
use crate::git;
use crate::model::*;
use crate::storage::{next_id, normalize_rel_path};
use crate::time::{parse_rfc3339, unix_now};
use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ReceiptInput {
    pub contract_id: String,
    pub outcome: String,
    pub changed_files: Vec<String>,
    pub referenced_ids: Vec<String>,
    pub checks_run: Vec<String>,
    pub checks_not_run: Vec<String>,
    pub notes: String,
}

/// Claimed changes compared with the contract scope and with what git observed.
struct FileReconciliation {
    out_of_scope: Vec<String>,
    unconfirmed: Vec<String>,
    unclaimed: Vec<String>,
}

impl FileReconciliation {
    fn new(claimed: &[String], observed: Option<&Vec<String>>, contract: &WorkerContract) -> Self {
        let readonly = READONLY_ROLES.contains(&contract.role.as_str());
        let out_of_scope = claimed
            .iter()
            .filter(|f| readonly || !git::path_is_owned(f, &contract.owned_paths))
            .cloned()
            .collect();
        let Some(obs) = observed else {
            return Self {
                out_of_scope,
                unconfirmed: Vec::new(),
                unclaimed: Vec::new(),
            };
        };
        let unconfirmed = claimed
            .iter()
            .filter(|f| !obs.contains(f))
            .cloned()
            .collect();
        let unclaimed = obs
            .iter()
            .filter(|f| {
                !claimed.contains(f)
                    && !contract.owned_paths.is_empty()
                    && git::path_is_owned(f, &contract.owned_paths)
            })
            .cloned()
            .collect();
        Self {
            out_of_scope,
            unconfirmed,
            unclaimed,
        }
    }

    fn is_clean(&self) -> bool {
        self.out_of_scope.is_empty() && self.unconfirmed.is_empty() && self.unclaimed.is_empty()
    }
}

/// Required checks neither run nor explicitly declared as not run.
fn unaccounted_checks(
    state: &BurnerState,
    input: &ReceiptInput,
    contract: &WorkerContract,
) -> Vec<String> {
    let ran_names: Vec<String> = input
        .checks_run
        .iter()
        .filter_map(|id| state.checks.get(id).map(|c| c.name.clone()))
        .collect();
    contract
        .required_checks
        .iter()
        .filter(|c| !ran_names.contains(c) && !input.checks_not_run.contains(c))
        .cloned()
        .collect()
}

/// An expired lease outranks any discrepancy.
fn receipt_status(contract: &WorkerContract, reconciled: bool) -> ContractStatus {
    let expired = parse_rfc3339(&contract.lease_expires_at).is_some_and(|t| t <= unix_now());
    if expired {
        ContractStatus::LeaseExpired
    } else if reconciled {
        ContractStatus::Completed
    } else {
        ContractStatus::Discrepant
    }
}

fn reconcile_receipt(
    s: &mut BurnerState,
    now: &str,
    input: &ReceiptInput,
    contract: &WorkerContract,
    observed: Option<Vec<String>>,
) -> Result<(ReceiptRecord, String)> {
    let referenced = input.referenced_ids.iter().chain(input.checks_run.iter());
    require_known(referenced, |id| s.knows_id(id), "referenced")?;
    let claimed: Vec<String> = input
        .changed_files
        .iter()
        .map(|f| normalize_rel_path(f))
        .collect::<Result<_>>()?;
    let files = FileReconciliation::new(&claimed, observed.as_ref(), contract);
    let unaccounted = unaccounted_checks(s, input, contract);
    let status = receipt_status(contract, files.is_clean() && unaccounted.is_empty());
    let notes = if unaccounted.is_empty() {
        input.notes.clone()
    } else {
        let missing = unaccounted.join(", ");
        format!("{} [required checks unaccounted: {missing}]", input.notes)
    };
    let id = next_id("rcpt", s.receipts.len());
    let rec = ReceiptRecord {
        id: id.clone(),
        contract_id: input.contract_id.clone(),
        outcome: input.outcome.clone(),
        changed_files: claimed,
        observed_changed_files: observed,
        out_of_scope_files: files.out_of_scope,
        unconfirmed_files: files.unconfirmed,
        unclaimed_files: files.unclaimed,
        referenced_ids: input.referenced_ids.clone(),
        checks_run: input.checks_run.clone(),
        checks_not_run: input.checks_not_run.clone(),
        notes,
        status,
        recorded_at: now.into(),
    };
    if let Some(c) = s.worker_contracts.get_mut(&input.contract_id) {
        c.status = status;
    }
    s.receipts.insert(id.clone(), rec.clone());
    let summary = format!("Receipt {id} for {} = {status:?}", input.contract_id);
    Ok((rec, summary))
}

/// Detects receipts that restate persisted finding or evidence bodies (no-duplicate-echo contract).
pub fn duplicate_echo(state: &BurnerState, text: &str) -> Option<String> {
    const MIN: usize = 80;
    let norm = |s: &str| {
        s.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    };
    let text = norm(text);
    if text.len() < MIN {
        return None;
    }
    let bodies = state
        .findings
        .values()
        .map(|f| (f.id.as_str(), f.explanation.as_str()))
        .chain(
            state
                .evidence
                .values()
                .map(|ev| (ev.id.as_str(), ev.summary.as_str())),
        )
        .chain(
            state
                .checks
                .values()
                .map(|c| (c.id.as_str(), c.summary.as_str())),
        );
    bodies
        .map(|(id, body)| (id, norm(body)))
        .filter(|(_, body)| body.len() >= MIN)
        .find(|(_, body)| {
            let window: String = body.chars().take(MIN).collect();
            text.contains(&window) || body.contains(&text)
        })
        .map(|(id, _)| id.to_string())
}

impl BurnerEngine {
    /// Records a worker receipt and reconciles claimed changes against git.
    pub fn record_receipt(&self, input: ReceiptInput) -> Result<ReceiptRecord> {
        non_empty("outcome", &input.outcome)?;
        let receipt_text = format!("{} {}", input.outcome, input.notes);
        if estimate_tokens(&receipt_text) > RECEIPT_BUDGET_TOKENS as usize {
            self.guard("receipt_budget", None, &input.contract_id);
            return Err(format!("receipt exceeds {RECEIPT_BUDGET_TOKENS} tokens; reference recorded ids instead of restating them"));
        }
        let state = self.state()?;
        if let Some(echo) = duplicate_echo(&state, &input.notes) {
            self.guard("no_duplicate_echo", None, &echo);
            return Err(format!(
                "receipt notes repeat persisted content of {echo}; reference the id instead"
            ));
        }
        let contract = state
            .worker_contracts
            .get(&input.contract_id)
            .cloned()
            .ok_or_else(|| format!("worker contract not found: {}", input.contract_id))?;
        let observed = git::changed_files(self.root(), &contract.base_commit);
        self.mutate("receipt_record", |s, now| {
            reconcile_receipt(s, now, &input, &contract, observed)
        })
        .inspect(|rec| {
            if rec.status != ContractStatus::Completed {
                self.guard(
                    "receipt_reconciliation",
                    None,
                    &format!("{} {:?}", rec.id, rec.status),
                );
            }
        })
    }
}
