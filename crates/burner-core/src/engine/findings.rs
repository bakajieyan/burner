use super::{effective_policy, non_empty, require_known, BurnerEngine, Result};
use crate::audit::redact_secrets;
use crate::model::*;
use crate::storage::next_id;
use serde::Deserialize;

const SEVERITIES: &[&str] = &["critical", "high", "medium", "low", "info", "blocker"];

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct FindingInput {
    pub gate: String,
    pub dedup_key: String,
    pub category: String,
    pub severity: String,
    pub confidence: String,
    pub evidence: Vec<String>,
    pub affected_resource: String,
    pub explanation: String,
    pub reproduction: String,
    pub recommended_resolution: String,
    pub status: Option<String>,
    pub resolution_evidence: Vec<String>,
    pub review_round: Option<u8>,
}

impl FindingInput {
    fn severity(&self) -> Result<String> {
        let severity = self.severity.trim().to_ascii_lowercase();
        if !SEVERITIES.contains(&severity.as_str()) {
            return Err(
                "severity must be one of critical, high, medium, low, info, blocker".into(),
            );
        }
        Ok(severity)
    }

    fn requested_status(&self) -> Result<FindingStatus> {
        let status = match self
            .status
            .as_deref()
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            None | Some("open") => FindingStatus::Open,
            Some("resolved") => FindingStatus::Resolved,
            Some("escalated") => FindingStatus::Escalated,
            Some(other) => {
                return Err(format!(
                    "unknown finding status {other}; expected open, resolved or escalated"
                ))
            }
        };
        if status == FindingStatus::Resolved && self.resolution_evidence.is_empty() {
            return Err("resolved findings require resolution_evidence ids".into());
        }
        Ok(status)
    }

    fn merge_into(
        &self,
        existing: &mut FindingRecord,
        status: FindingStatus,
        round: u8,
        now: &str,
    ) {
        existing.status = status;
        existing.review_round = existing.review_round.max(round);
        existing
            .resolution_evidence
            .extend(self.resolution_evidence.iter().cloned());
        existing.evidence.extend(self.evidence.iter().cloned());
        existing.evidence.sort();
        existing.evidence.dedup();
        existing.updated_at = now.into();
    }

    /// New findings need every descriptive field; deduplicated ones do not.
    fn new_record(
        &self,
        id: String,
        gate: GateId,
        severity: String,
        status: FindingStatus,
        round: u8,
        now: &str,
    ) -> Result<FindingRecord> {
        for (f, v) in [
            ("category", &self.category),
            ("confidence", &self.confidence),
            ("affected_resource", &self.affected_resource),
            ("explanation", &self.explanation),
            ("reproduction", &self.reproduction),
            ("recommended_resolution", &self.recommended_resolution),
        ] {
            non_empty(f, v)?;
        }
        Ok(FindingRecord {
            id,
            gate,
            dedup_key: self.dedup_key.clone(),
            category: self.category.clone(),
            severity,
            confidence: self.confidence.clone(),
            evidence: self.evidence.clone(),
            affected_resource: self.affected_resource.clone(),
            explanation: redact_secrets(&self.explanation),
            reproduction: self.reproduction.clone(),
            recommended_resolution: self.recommended_resolution.clone(),
            status,
            resolution_evidence: self.resolution_evidence.clone(),
            review_round: round,
            recorded_at: now.into(),
            updated_at: now.into(),
        })
    }
}

impl BurnerEngine {
    /// Review finding with deduplication and bounded review convergence.
    pub fn record_finding(&self, input: FindingInput) -> Result<FindingRecord> {
        let gate =
            GateId::parse(&input.gate).ok_or_else(|| format!("unknown gate {}", input.gate))?;
        non_empty("dedup_key", &input.dedup_key)?;
        let severity = input.severity()?;
        let requested = input.requested_status()?;
        let max_rounds = effective_policy(&self.state()?).max_review_rounds;
        let round = input.review_round.unwrap_or(1).max(1);
        let escalate = round > max_rounds && requested != FindingStatus::Resolved;
        let status = if escalate {
            FindingStatus::Escalated
        } else {
            requested
        };
        let out = self.mutate("finding_record", |s, now| {
            let cited = input
                .evidence
                .iter()
                .chain(input.resolution_evidence.iter());
            require_known(cited, |id| s.knows_id(id), "evidence")?;
            let duplicate = s
                .findings
                .values_mut()
                .find(|f| f.dedup_key == input.dedup_key && f.gate == gate);
            if let Some(existing) = duplicate {
                input.merge_into(existing, status, round, now);
                let summary = format!("Finding {} deduplicated -> {status:?}", existing.id);
                return Ok((existing.clone(), summary));
            }
            let id = next_id("fnd", s.findings.len());
            let summary = format!("Finding {id} {severity} {status:?} on {}", gate.as_str());
            let rec = input.new_record(id.clone(), gate, severity, status, round, now)?;
            s.findings.insert(id, rec.clone());
            Ok((rec, summary))
        })?;
        if escalate {
            self.guard(
                "review_convergence",
                Some(gate),
                &format!(
                    "{} exceeded {max_rounds} review rounds; escalated as unresolved",
                    out.id
                ),
            );
        }
        Ok(out)
    }
}
