use super::{active_kill_switches, e, effective_policy, BurnerEngine, Result};
use crate::crypto::sha256_hex;
use crate::docs;
use crate::model::*;
use crate::time::{now_rfc3339, parse_rfc3339, unix_now};
use std::fs;

/// Reasons block a gate; notes are informational only.
pub(super) struct GateReport<'a> {
    pub(super) engine: &'a BurnerEngine,
    pub(super) state: &'a BurnerState,
    pub(super) gate: GateId,
    pub(super) policy: EffectivePolicy,
    pub(super) now: i64,
    pub(super) reasons: Vec<String>,
    pub(super) notes: Vec<String>,
}

impl<'a> GateReport<'a> {
    fn new(engine: &'a BurnerEngine, state: &'a BurnerState, gate: GateId) -> Self {
        Self {
            engine,
            state,
            gate,
            policy: effective_policy(state),
            now: unix_now(),
            reasons: Vec::new(),
            notes: Vec::new(),
        }
    }

    fn control_plane(&mut self) {
        if self.policy.control_plane_stale {
            self.notes
                .push("control-plane-stale: repository baseline only".to_string());
        }
        for ks in active_kill_switches(self.state) {
            self.kill_switch(ks);
        }
    }

    fn kill_switch(&mut self, ks: &KillSwitch) {
        let gate = self.gate;
        match ks.scope {
            KillSwitchScope::Org if gate.is_promotion_gate() => self.reasons.push(format!(
                "organization kill switch {} freezes releases and promotions: {}",
                ks.id, ks.reason
            )),
            KillSwitchScope::Release
                if gate.index() >= GateId::G12.index()
                    && gate.index() <= GateId::G14.index()
                    && ks.target.is_some()
                    && ks.target == self.state.release_version =>
            {
                self.reasons.push(format!(
                    "release kill switch {} blocks version {}",
                    ks.id,
                    ks.target.clone().unwrap_or_default()
                ))
            }
            KillSwitchScope::Feature => self.notes.push(format!(
                "feature {} forced off by {}",
                ks.target.clone().unwrap_or_default(),
                ks.id
            )),
            _ => {}
        }
    }

    fn artifacts(&mut self, artifacts: &[&ArtifactRecord]) {
        let missing = self
            .gate
            .required_artifact_kinds()
            .iter()
            .filter(|kind| !artifacts.iter().any(|a| a.kind == **kind))
            .map(|kind| format!("missing artifact kind {kind}"));
        self.reasons.extend(missing);
        let drifted: Vec<String> = artifacts
            .iter()
            .filter_map(|art| self.artifact_drift(art))
            .collect();
        self.reasons.extend(drifted);
    }

    fn artifact_drift(&self, art: &ArtifactRecord) -> Option<String> {
        let on_disk = self
            .engine
            .storage
            .resolve_workspace_file(&art.path)
            .and_then(|(p, _)| fs::read(p).map_err(e));
        match on_disk {
            Ok(bytes) if sha256_hex(&bytes) == art.sha256 => None,
            Ok(_) => Some(format!(
                "artifact {} ({}) digest mismatch; re-register after review",
                art.id, art.path
            )),
            Err(_) => Some(format!(
                "artifact {} ({}) missing on disk",
                art.id, art.path
            )),
        }
    }

    fn checks(&mut self) {
        let (state, gate) = (self.state, self.gate);
        for chk in state.active_checks(gate) {
            self.check(chk);
        }
        let count = |wanted: CheckState| {
            state
                .active_checks(gate)
                .filter(|c| c.state == wanted)
                .count()
        };
        let passed = count(CheckState::Passed);
        let justified_na = count(CheckState::NotApplicable);
        if gate.requires_executed_check()
            && passed == 0
            && !(gate == GateId::G6 && justified_na > 0)
        {
            self.reasons
                .push(format!("no passed check recorded for {}", gate.as_str()));
        }
    }

    fn check(&mut self, chk: &CheckRecord) {
        let now = self.now;
        let quarantine = chk
            .quarantine
            .as_ref()
            .filter(|q| parse_rfc3339(&q.expires_at).is_some_and(|t| t > now));
        match (chk.state, quarantine) {
            (CheckState::Passed, _) => {}
            (CheckState::NotApplicable, _) => self
                .notes
                .push(format!("{} not applicable: {}", chk.name, chk.summary)),
            (CheckState::Failed | CheckState::Inconclusive, Some(q)) => self.notes.push(format!(
                "{} quarantined by {} until {}",
                chk.name, q.owner, q.expires_at
            )),
            (other, _) => self.reasons.push(format!(
                "check {} ({}) is {} (only passed satisfies a gate)",
                chk.id,
                chk.name,
                other.as_str()
            )),
        }
    }

    fn findings(&mut self) {
        let gate = self.gate;
        let blocking = self
            .state
            .findings
            .values()
            .filter(|f| f.gate == gate && f.is_blocking())
            .map(|f| {
                format!(
                    "unresolved {} finding {} ({:?})",
                    f.severity, f.id, f.status
                )
            });
        self.reasons.extend(blocking);
    }

    fn docs_tree(&mut self) {
        if !self.gate.requires_docs_tree() {
            return;
        }
        let report = docs::validate(self.engine.root());
        if !report.valid {
            self.reasons.push(format!(
                "docs tree incomplete: {} missing, {} stubs, {} unlabeled, {} empty collections",
                report.missing.len(),
                report.stubs.len(),
                report.unlabeled.len(),
                report.empty_collections.len()
            ));
        }
    }

    fn completeness(&mut self) {
        if !self.gate.requires_completeness_ledger() {
            return;
        }
        if self.state.completeness.is_empty() {
            self.reasons.push("completeness ledger is empty".into());
        }
        let blocking: &[CompletenessStatus] = if self.gate == GateId::G0 {
            &[CompletenessStatus::Missing, CompletenessStatus::Conflicted]
        } else {
            &[
                CompletenessStatus::Missing,
                CompletenessStatus::Conflicted,
                CompletenessStatus::Unknown,
                CompletenessStatus::Unverified,
            ]
        };
        let open = self
            .state
            .completeness
            .values()
            .filter(|c| blocking.contains(&c.status))
            .map(|c| {
                format!(
                    "completeness item {} ({}) is {}",
                    c.id,
                    c.item,
                    c.status.as_str()
                )
            });
        self.reasons.extend(open);
    }

    fn review_depth(&mut self) {
        let reviews = self
            .state
            .evidence
            .values()
            .filter(|ev| ev.gate == self.gate && ev.kind == "review")
            .count();
        if reviews < self.policy.min_review_depth as usize {
            self.reasons.push(format!(
                "{reviews} review evidence record(s); policy requires {} (risk-scaled review depth)",
                self.policy.min_review_depth
            ));
        }
    }

    fn gate_rules(&mut self, artifacts: &[&ArtifactRecord]) {
        self.environment_promotion();
        match self.gate {
            GateId::G4 => self.review_depth(),
            GateId::G12 => self.release_version(artifacts),
            GateId::G13 => self.error_budget(),
            GateId::G14 => {
                self.error_budget();
                self.production_deployment();
                self.audit_chain();
            }
            GateId::G15 => self.operations_hygiene(),
            _ => {}
        }
    }
}

impl BurnerEngine {
    /// Pure gate computation; never mutates state.
    pub fn compute_gate(&self, state: &BurnerState, gate: GateId) -> GateEvaluation {
        let mut report = GateReport::new(self, state, gate);
        report.control_plane();
        let artifacts: Vec<&ArtifactRecord> = state.active_artifacts(gate).collect();
        report.artifacts(&artifacts);
        report.checks();
        report.findings();
        report.docs_tree();
        report.completeness();
        report.gate_rules(&artifacts);
        GateEvaluation {
            gate,
            passed: report.reasons.is_empty(),
            reasons: report.reasons,
            notes: report.notes,
            control_plane_stale: report.policy.control_plane_stale,
            commit: self.head(),
            evaluated_at: now_rfc3339(),
        }
    }

    /// Evaluates a gate strictly (no waiver path) and persists the result.
    pub fn evaluate_gate(&self, gate: GateId) -> Result<GateEvaluation> {
        let eval = self.mutate("gate_evaluate", |s, _| {
            let eval = self.compute_gate(s, gate);
            s.gate_evaluations
                .insert(gate.as_str().into(), eval.clone());
            Ok((
                eval.clone(),
                format!("Gate {} passed={}", gate.as_str(), eval.passed),
            ))
        })?;
        if !eval.passed {
            self.guard(
                &format!("gate_{}", gate.as_str()),
                Some(gate),
                &eval.reasons.join("; "),
            );
        }
        Ok(eval)
    }
}
