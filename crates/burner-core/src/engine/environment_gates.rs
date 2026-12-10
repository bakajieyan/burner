use super::gates::GateReport;
use super::practice::latest_practices;
use crate::environments;
use crate::model::*;
use crate::practices;

/// Digest of the current (not superseded) immutable artifact, if one is registered.
pub(super) fn current_artifact_digest(state: &BurnerState) -> Option<String> {
    state
        .artifacts
        .values()
        .rfind(|a| a.kind == "immutable-artifact" && a.superseded_by.is_none())
        .map(|a| a.sha256.clone())
}

/// The environment each promotion gate moves the artifact into.
fn promotion_target(gate: GateId) -> Option<&'static str> {
    match gate {
        GateId::G9 => Some("development"),
        GateId::G10 => Some("integration"),
        GateId::G11 => Some("staging"),
        GateId::G13 => Some("canary"),
        GateId::G14 => Some("production"),
        _ => None,
    }
}

impl GateReport<'_> {
    /// G9-G11, G13, G14: the same immutable artifact reaches every environment in promotion
    /// order, and each environment attests its policies and has no unreconciled drift.
    pub(super) fn environment_promotion(&mut self) {
        let Some(target) = promotion_target(self.gate) else {
            return;
        };
        let digest = current_artifact_digest(self.state);
        let records = latest_practices(self.state, practices::ENVIRONMENT, "environment");
        let mut path = environments::predecessors(target);
        path.push(target);
        for name in path {
            self.environment(name, &records, digest.as_deref());
        }
    }

    fn environment(&mut self, name: &str, records: &[&PracticeRecord], digest: Option<&str>) {
        let Some(record) = records.iter().find(|r| r.payload["environment"] == name) else {
            self.reasons.push(format!(
                "no {name} environment record (practice environment)"
            ));
            return;
        };
        if digest.is_some_and(|d| record.payload["artifact_digest"] != d) {
            self.reasons.push(format!(
                "{name} runs a different artifact than the registered immutable-artifact digest"
            ));
        }
        self.reasons.extend(environments::blockers(&record.payload));
    }
}
