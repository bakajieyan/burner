use super::{non_empty, BurnerEngine, Result};
use crate::conventions::{is_conventional_branch, is_conventional_commit};
use crate::git;
use crate::model::*;
use crate::schema;
use crate::storage::next_id;
use crate::time::{parse_rfc3339, rfc3339, unix_now};
use serde::Deserialize;
use serde_json::Value;
use std::fs;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CheckInput {
    pub gate: String,
    pub name: String,
    pub profile: String,
    pub state: String,
    pub command: Option<String>,
    pub summary: String,
    pub output: Option<String>,
    pub timed_out: bool,
    pub quarantine_owner: Option<String>,
    pub quarantine_expires_at: Option<String>,
    pub quarantine_reason: Option<String>,
}

impl CheckInput {
    fn check_state(&self) -> Result<CheckState> {
        let state = CheckState::parse(&self.state).ok_or_else(|| {
            format!(
                "unknown check state {}; expected one of {}",
                self.state,
                CheckState::ALL.map(|c| c.as_str()).join(", ")
            )
        })?;
        let state = if self.timed_out {
            CheckState::Inconclusive
        } else {
            state
        };
        if matches!(state, CheckState::Passed | CheckState::Failed)
            && self.command.as_deref().is_none_or(|c| c.trim().is_empty())
        {
            return Err("passed and failed checks require the command that was executed".into());
        }
        if state == CheckState::NotApplicable && self.summary.trim().is_empty() {
            return Err("not_applicable requires a justification in summary".into());
        }
        Ok(state)
    }

    fn quarantine(&self) -> Result<Option<Quarantine>> {
        let (owner, expires) = match (&self.quarantine_owner, &self.quarantine_expires_at) {
            (Some(owner), Some(expires)) => (owner, expires),
            (None, None) => return Ok(None),
            _ => return Err("quarantine requires both an owner and an expiry".into()),
        };
        non_empty("quarantine_owner", owner)?;
        let at = parse_rfc3339(expires).ok_or("quarantine_expires_at must be RFC 3339")?;
        if at <= unix_now() {
            return Err("quarantine_expires_at must be in the future".into());
        }
        Ok(Some(Quarantine {
            owner: owner.clone(),
            expires_at: rfc3339(at),
            reason: self.quarantine_reason.clone().unwrap_or_default(),
        }))
    }
}

/// Returns the check state, subject count, offender count and offending subjects.
fn lint_subjects(subjects: &[String]) -> (&'static str, usize, usize, String) {
    let offenders: Vec<&str> = subjects
        .iter()
        .map(String::as_str)
        .filter(|s| !s.starts_with("Merge ") && !is_conventional_commit(s))
        .collect();
    let state = if subjects.is_empty() {
        "not_executed"
    } else if offenders.is_empty() {
        "passed"
    } else {
        "failed"
    };
    (state, subjects.len(), offenders.len(), offenders.join("\n"))
}

impl BurnerEngine {
    pub fn record_check(&self, input: CheckInput) -> Result<CheckRecord> {
        let gate =
            GateId::parse(&input.gate).ok_or_else(|| format!("unknown gate {}", input.gate))?;
        non_empty("name", &input.name)?;
        let state = input.check_state()?;
        let quarantine = input.quarantine()?;
        let output_blob_sha256 = self.redacted_blob(input.output.as_deref())?;
        self.mutate("check_record", |s, now| {
            let id = next_id("chk", s.checks.len());
            s.checks
                .values_mut()
                .filter(|p| p.gate == gate && p.name == input.name && p.superseded_by.is_none())
                .for_each(|p| p.superseded_by = Some(id.clone()));
            let rec = CheckRecord {
                id: id.clone(),
                gate,
                name: input.name.clone(),
                profile: if input.profile.is_empty() {
                    "default".into()
                } else {
                    input.profile.clone()
                },
                state,
                command: input.command.clone(),
                summary: input.summary.clone(),
                output_blob_sha256,
                quarantine,
                recorded_at: now.into(),
                superseded_by: None,
            };
            s.checks.insert(id.clone(), rec.clone());
            Ok((
                rec,
                format!("Check {id} {} = {}", input.name, state.as_str()),
            ))
        })
    }

    /// Validates a JSON definition against a schema and records the result as a check.
    pub fn json_validate(
        &self,
        definition_path: &str,
        schema_path: &str,
        gate: GateId,
    ) -> Result<(CheckRecord, usize)> {
        let read = |p: &str| -> Result<Value> {
            let (full, norm) = self.storage.resolve_workspace_file(p)?;
            let text = fs::read_to_string(&full).map_err(|err| format!("{norm}: {err}"))?;
            serde_json::from_str(&text).map_err(|err| format!("{norm}: invalid JSON: {err}"))
        };
        let errors = match (read(definition_path), read(schema_path)) {
            (Ok(d), Ok(s)) => schema::validate(&d, &s),
            (Err(err), _) | (_, Err(err)) => vec![err],
        };
        let state = if errors.is_empty() {
            "passed"
        } else {
            "failed"
        };
        let count = errors.len();
        let rec = self.record_check(CheckInput {
            gate: gate.as_str().into(),
            name: format!("json-schema:{definition_path}"),
            profile: "canonical-json".into(),
            state: state.into(),
            command: Some(format!(
                "burner json-validate {definition_path} {schema_path}"
            )),
            summary: format!("{count} schema error(s)"),
            output: (!errors.is_empty()).then(|| errors.join("\n")),
            ..Default::default()
        })?;
        Ok((rec, count))
    }

    /// Conventional Commits validation over a git range, recorded as a G3 check.
    pub fn commit_lint(&self, range: &str) -> Result<(CheckRecord, usize, usize)> {
        let (state, total, bad, output) = match git::commit_subjects(self.root(), range) {
            None => ("unavailable", 0, 0, format!("git log {range} unavailable")),
            Some(subjects) => lint_subjects(&subjects),
        };
        let rec = self.record_check(CheckInput {
            gate: "G3".into(),
            name: "conventional-commits".into(),
            profile: "commits".into(),
            state: state.into(),
            command: Some(format!("git log --format=%s {range}")),
            summary: format!("{bad} of {total} commit subject(s) are not Conventional Commits"),
            output: Some(output),
            ..Default::default()
        })?;
        Ok((rec, total, bad))
    }

    /// Conventional Branch validation of `branch` (default: the checked-out branch),
    /// recorded as a G3 check. A detached HEAD is unavailable, never a pass.
    pub fn branch_lint(&self, branch: Option<String>) -> Result<CheckRecord> {
        let name = branch.or_else(|| git::current_branch(self.root()));
        let (state, summary) = match name.as_deref() {
            None => ("unavailable", "no branch is checked out".to_string()),
            Some(b) if is_conventional_branch(b) => {
                ("passed", format!("{b} follows Conventional Branch"))
            }
            Some(b) => (
                "failed",
                format!("{b} does not follow Conventional Branch (<type>/<description>)"),
            ),
        };
        self.record_check(CheckInput {
            gate: "G3".into(),
            name: "conventional-branch".into(),
            profile: "commits".into(),
            state: state.into(),
            command: Some("git rev-parse --abbrev-ref HEAD".into()),
            summary,
            ..Default::default()
        })
    }
}
