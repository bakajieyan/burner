use super::gates::GateReport;
use super::parse_semver;
use super::practice::latest_practices;
use crate::audit::{read_all, verify_chain};
use crate::git;
use crate::model::*;
use crate::practices;
use crate::time::parse_rfc3339;
use std::fs;

impl GateReport<'_> {
    /// G12: Semantic Versioning, minimum safe version and changelog coverage.
    pub(super) fn release_version(&mut self, artifacts: &[&ArtifactRecord]) {
        let state = self.state;
        let Some(v) = state.release_version.as_deref() else {
            self.reasons
                .push("release version not set (Semantic Versioning)".into());
            return;
        };
        let below_minimum = self
            .policy
            .min_safe_version
            .as_deref()
            .and_then(parse_semver)
            .is_some_and(|min| parse_semver(v).is_some_and(|cur| cur < min));
        if below_minimum {
            self.reasons
                .push(format!("release {v} is below the minimum safe version"));
        }
        let storage = &self.engine.storage;
        let in_changelog = artifacts.iter().filter(|a| a.kind == "changelog").any(|a| {
            storage
                .resolve_workspace_file(&a.path)
                .ok()
                .and_then(|(p, _)| fs::read_to_string(p).ok())
                .is_some_and(|t| t.contains(v))
        });
        if !in_changelog {
            self.reasons
                .push(format!("CHANGELOG does not mention release {v}"));
        }
    }

    /// G13 and G14: exhausted SLO error budgets restrict risky releases.
    pub(super) fn error_budget(&mut self) {
        let exhausted: Vec<String> = latest_practices(self.state, practices::SLO, "service")
            .into_iter()
            .filter(|slo| {
                slo.payload["error_budget_remaining"]
                    .as_f64()
                    .is_some_and(|b| b <= 0.0)
            })
            .map(|slo| {
                format!(
                    "error budget exhausted for {}; risky releases restricted",
                    slo.payload["service"].as_str().unwrap_or("service")
                )
            })
            .collect();
        self.reasons.extend(exhausted);
    }

    /// G14: an unexpired production approval must match the current commit and artifact digest.
    pub(super) fn production_deployment(&mut self) {
        let (state, now) = (self.state, self.now);
        let head = self.engine.head();
        let digest = state
            .artifacts
            .values()
            .rfind(|a| a.kind == "immutable-artifact" && a.superseded_by.is_none())
            .map(|a| a.sha256.clone());
        let candidates: Vec<&ApprovalRecord> = state
            .approvals
            .values()
            .filter(|a| a.category == ApprovalCategory::ProductionDeployment)
            .collect();
        let valid = candidates.iter().rev().find(|a| {
            matches!(
                a.decision,
                ApprovalDecision::StagedForHumanExecution | ApprovalDecision::Approved
            ) && parse_rfc3339(&a.expiry).is_some_and(|t| t > now)
                && (head == git::NO_GIT || a.revision.commit == head)
                && (digest.is_none() || a.revision.artifact_digest == digest)
        });
        match valid {
            Some(a) if a.decision == ApprovalDecision::StagedForHumanExecution => {
                self.notes.push(format!("{} staged_for_human_execution at {}", a.id, a.staged_manifest_path))
            }
            Some(_) => {}
            None => self.reasons.push(
                "no unexpired production_deployment approval tied to the current commit and artifact digest".into(),
            ),
        }
        if candidates
            .last()
            .is_some_and(|a| a.decision == ApprovalDecision::Rejected)
        {
            self.reasons
                .push("latest production_deployment approval was rejected".into());
        }
    }

    pub(super) fn audit_chain(&mut self) {
        match read_all(&self.engine.storage.audit_path()) {
            Ok(entries) if verify_chain(&entries).is_none() => {}
            _ => self.reasons.push("audit hash chain is broken".into()),
        }
    }

    /// G15: expired feature flags must be removed and incidents need a postmortem.
    pub(super) fn operations_hygiene(&mut self) {
        let (state, now) = (self.state, self.now);
        let stale_flags: Vec<String> = latest_practices(state, practices::FEATURE_FLAG, "flag_id")
            .into_iter()
            .filter(|flag| {
                let expired = flag.payload["expires_at"]
                    .as_str()
                    .and_then(parse_rfc3339)
                    .is_some_and(|t| t <= now);
                expired && flag.payload["lifecycle"] != "flag-removal"
            })
            .map(|flag| {
                format!(
                    "feature flag {} expired without removal",
                    flag.payload["flag_id"].as_str().unwrap_or("?")
                )
            })
            .collect();
        self.reasons.extend(stale_flags);
        let live = |kind: &str| {
            state
                .artifacts
                .values()
                .any(|a| a.kind == kind && a.superseded_by.is_none())
        };
        if live("incident-report") && !live("postmortem") {
            self.reasons
                .push("incident recorded without a postmortem".into());
        }
    }
}
