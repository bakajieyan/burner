use super::{e, non_empty, require_known, BurnerEngine, Result};
use crate::audit::redact_secrets;
use crate::model::*;
use crate::storage::next_id;
use crate::time::{parse_rfc3339, rfc3339, unix_now};
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ApprovalInput {
    pub category: String,
    pub requester: String,
    pub action: String,
    pub resource: String,
    pub environment: String,
    pub risk: String,
    pub impact: String,
    pub alternatives: String,
    pub reversibility: String,
    pub evidence: Vec<String>,
    pub expiry_hours: Option<u32>,
    pub artifact_digest: Option<String>,
    pub migration_version: Option<String>,
}

impl ApprovalInput {
    fn category(&self) -> Result<ApprovalCategory> {
        let category = ApprovalCategory::parse(&self.category).ok_or_else(|| {
            format!(
                "unknown approval category {}; expected one of {}",
                self.category,
                ApprovalCategory::ALL.map(|c| c.as_str()).join(", ")
            )
        })?;
        for (f, v) in [
            ("action", &self.action),
            ("resource", &self.resource),
            ("environment", &self.environment),
            ("risk", &self.risk),
            ("impact", &self.impact),
            ("alternatives", &self.alternatives),
            ("reversibility", &self.reversibility),
        ] {
            non_empty(f, v)?;
        }
        Ok(category)
    }

    fn staged_record(
        &self,
        id: String,
        category: ApprovalCategory,
        revision: RevisionRef,
        now: &str,
    ) -> ApprovalRecord {
        let expiry_secs = 3600 * self.expiry_hours.unwrap_or(24).clamp(1, 720) as i64;
        ApprovalRecord {
            id,
            category,
            requester: if self.requester.is_empty() {
                "burner-agent".into()
            } else {
                self.requester.clone()
            },
            approver: None,
            action: self.action.clone(),
            resource: self.resource.clone(),
            environment: self.environment.clone(),
            risk: self.risk.clone(),
            impact: self.impact.clone(),
            alternatives: self.alternatives.clone(),
            reversibility: self.reversibility.clone(),
            evidence: self.evidence.clone(),
            decision: ApprovalDecision::StagedForHumanExecution,
            timestamp: now.into(),
            expiry: rfc3339(unix_now() + expiry_secs),
            execution_result: "not_executed".into(),
            revision,
            staged_manifest_path: String::new(),
        }
    }
}

impl BurnerEngine {
    /// Stages an irreversible operation for human execution; the sequence continues.
    pub fn stage_approval(&self, input: ApprovalInput) -> Result<ApprovalRecord> {
        let category = input.category()?;
        let commit = self.head();
        self.mutate("approval_stage", |s, now| {
            require_known(&input.evidence, |id| s.knows_id(id), "evidence")?;
            let artifact_digest = input.artifact_digest.clone().or_else(|| {
                s.artifacts
                    .values()
                    .rfind(|a| a.kind == "immutable-artifact" && a.superseded_by.is_none())
                    .map(|a| a.sha256.clone())
            });
            let id = next_id("apr", s.approvals.len());
            let revision = RevisionRef {
                commit,
                artifact_digest,
                migration_version: input.migration_version.clone(),
            };
            let mut rec = input.staged_record(id.clone(), category, revision, now);
            rec.staged_manifest_path = self.write_manifest(&rec)?;
            s.approvals.insert(id.clone(), rec.clone());
            Ok((
                rec,
                format!("Staged {id} {} for human execution", category.as_str()),
            ))
        })
    }

    /// Returns the workspace-relative path of the written manifest.
    fn write_manifest(&self, rec: &ApprovalRecord) -> Result<String> {
        let mut manifest = serde_json::to_value(rec).map_err(e)?;
        manifest["status"] = json!("staged_for_human_execution");
        manifest["instructions"] = json!(
            "Execute this exact action at this exact revision manually, then record the result with `burner-mcp approval <id> --approve|--reject --approver <name>` and `burner-mcp execution <id> --result <text>`."
        );
        let path = self
            .storage
            .write_staged_manifest(&rec.id, &manifest)
            .map_err(e)?;
        Ok(path
            .strip_prefix(self.root())
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/"))
    }

    /// Human-only decision path (CLI). A conversational "yes" is never an approval.
    pub fn decide_approval(
        &self,
        id: &str,
        approver: &str,
        approve: bool,
    ) -> Result<ApprovalDecision> {
        non_empty("approver", approver)?;
        let head = self.head();
        self.mutate("approval_decision", |s, now| {
            let rec = s.approvals.get_mut(id).ok_or_else(|| format!("unknown approval {id}"))?;
            if parse_rfc3339(&rec.expiry).is_some_and(|t| t <= unix_now()) {
                rec.decision = ApprovalDecision::Expired;
                return Err(format!("{id} expired at {}; stage a new approval", rec.expiry));
            }
            if rec.revision.commit != head {
                return Err(format!(
                    "{id} was staged for revision {} but HEAD is {head}; approvals never carry over to another revision",
                    rec.revision.commit
                ));
            }
            rec.decision = if approve { ApprovalDecision::Approved } else { ApprovalDecision::Rejected };
            rec.approver = Some(approver.into());
            let decision = rec.decision;
            Ok((decision, format!("{id} {decision:?} by {approver} at {now}")))
        })
    }

    pub fn record_execution_result(&self, id: &str, result: &str) -> Result<()> {
        non_empty("result", result)?;
        self.mutate("approval_execution", |s, _| {
            let rec = s
                .approvals
                .get_mut(id)
                .ok_or_else(|| format!("unknown approval {id}"))?;
            rec.execution_result = redact_secrets(result);
            Ok(((), format!("{id} execution result recorded")))
        })
    }
}
