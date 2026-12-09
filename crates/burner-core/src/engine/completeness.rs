use super::{non_empty, require_known, BurnerEngine, Result};
use crate::model::*;
use crate::storage::next_id;
use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CompletenessInput {
    pub item: String,
    pub dimension: String,
    pub status: String,
    pub evidence_ids: Vec<String>,
    pub correctness_note: String,
    pub completeness_note: String,
    pub adequacy_note: String,
    pub reviewer: String,
}

impl BurnerEngine {
    pub fn assess_completeness(&self, input: CompletenessInput) -> Result<String> {
        non_empty("item", &input.item)?;
        let status = CompletenessStatus::parse(&input.status).ok_or_else(|| {
            format!(
                "unknown completeness status {}; expected one of {}",
                input.status,
                CompletenessStatus::ALL.map(|c| c.as_str()).join(", ")
            )
        })?;
        if matches!(
            status,
            CompletenessStatus::Covered | CompletenessStatus::Partial
        ) && input.evidence_ids.is_empty()
        {
            return Err("absence of evidence is not evidence of absence: mark the item unknown or unverified, or cite evidence ids".into());
        }
        self.mutate("completeness_assess", |s, now| {
            require_known(&input.evidence_ids, |id| s.knows_id(id), "evidence")?;
            let existing = s
                .completeness
                .values()
                .find(|c| c.item == input.item)
                .map(|c| c.id.clone());
            let id = existing.unwrap_or_else(|| next_id("cmp", s.completeness.len()));
            s.completeness.insert(
                id.clone(),
                CompletenessEntry {
                    id: id.clone(),
                    item: input.item.clone(),
                    dimension: input.dimension,
                    status,
                    evidence_ids: input.evidence_ids,
                    correctness_note: input.correctness_note,
                    completeness_note: input.completeness_note,
                    adequacy_note: input.adequacy_note,
                    reviewer: input.reviewer,
                    recorded_at: now.into(),
                },
            );
            Ok((
                id.clone(),
                format!("Completeness {id} {} = {}", input.item, status.as_str()),
            ))
        })
    }

    pub fn record_repo_audit(
        &self,
        label: &str,
        statement: String,
        evidence_ref: Option<String>,
    ) -> Result<String> {
        let label = AuditStatementLabel::parse(label).ok_or_else(|| {
            format!(
                "unknown audit label {label}; expected one of {}",
                AuditStatementLabel::ALL.map(|c| c.as_str()).join(", ")
            )
        })?;
        non_empty("statement", &statement)?;
        if label.requires_evidence() && evidence_ref.as_deref().is_none_or(|r| r.trim().is_empty())
        {
            return Err(format!(
                "{} statements require evidence_ref",
                label.as_str()
            ));
        }
        self.mutate("repo_audit_record", |s, now| {
            let id = next_id("aud", s.repo_audit.len());
            s.repo_audit.insert(
                id.clone(),
                RepoAuditStatement {
                    id: id.clone(),
                    label,
                    statement,
                    evidence_ref,
                    recorded_at: now.into(),
                },
            );
            Ok((
                id.clone(),
                format!("Audit statement {id} {}", label.as_str()),
            ))
        })
    }
}
