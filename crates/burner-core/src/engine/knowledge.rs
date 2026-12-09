use super::{non_empty, require_known, BurnerEngine, Result};
use crate::model::*;
use crate::storage::next_id;
use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct KbSubmitInput {
    pub title: String,
    pub negative_knowledge: bool,
    pub ontology_class: String,
    pub provenance: String,
    pub applicability: String,
    pub summary: String,
    pub body: Option<String>,
    pub submitted_by: String,
}

impl BurnerEngine {
    pub fn kb_submit(&self, input: KbSubmitInput) -> Result<String> {
        non_empty("title", &input.title)?;
        non_empty("provenance", &input.provenance)?;
        non_empty("submitted_by", &input.submitted_by)?;
        let blob = self.redacted_blob(input.body.as_deref())?;
        self.mutate("kb_submit", |s, now| {
            let id = next_id("kb", s.kb_entries.len());
            s.kb_entries.insert(
                id.clone(),
                KbEntry {
                    id: id.clone(),
                    title: input.title,
                    negative_knowledge: input.negative_knowledge,
                    ontology_class: input.ontology_class,
                    provenance: input.provenance,
                    applicability: input.applicability,
                    stage: KbStage::Candidate,
                    version: 0,
                    summary: input.summary,
                    blob_sha256: blob,
                    submitted_by: input.submitted_by.clone(),
                    history: vec![KbStageChange {
                        stage: KbStage::Candidate,
                        by: input.submitted_by,
                        at: now.into(),
                    }],
                    recorded_at: now.into(),
                },
            );
            Ok((id.clone(), format!("KB candidate {id}")))
        })
    }

    pub fn kb_advance(&self, id: &str, to: &str, by: &str) -> Result<KbStage> {
        let next = KbStage::parse(to).ok_or_else(|| format!("unknown KB stage {to}"))?;
        non_empty("by", by)?;
        self.mutate("kb_advance", |s, now| {
            let entry = s
                .kb_entries
                .get_mut(id)
                .ok_or_else(|| format!("unknown KB entry {id}"))?;
            if !entry.stage.can_transition_to(next) {
                return Err(format!(
                    "KB transition {:?} -> {next:?} is not allowed",
                    entry.stage
                ));
            }
            if next == KbStage::Classified && entry.ontology_class.trim().is_empty() {
                return Err("classification requires ontology_class".into());
            }
            if next == KbStage::Approved && by == entry.submitted_by {
                return Err(
                    "approval requires an independent reviewer distinct from the submitter".into(),
                );
            }
            if next == KbStage::Published {
                entry.version += 1;
            }
            entry.stage = next;
            entry.history.push(KbStageChange {
                stage: next,
                by: by.into(),
                at: now.into(),
            });
            Ok((next, format!("KB {id} -> {next:?}")))
        })
    }

    /// Documentation alone never reaches level 3 or above.
    pub fn record_maturity(
        &self,
        discipline: String,
        level: u8,
        evidence_ids: Vec<String>,
    ) -> Result<String> {
        non_empty("discipline", &discipline)?;
        if level > 5 {
            return Err("maturity level must be between 0 and 5".into());
        }
        self.mutate("maturity_record", |s, now| {
            require_known(&evidence_ids, |id| s.knows_id(id), "evidence")?;
            if level >= 1 && evidence_ids.is_empty() {
                return Err("levels 1-5 require evidence ids".into());
            }
            let passed_check = evidence_ids
                .iter()
                .any(|id| s.checks.get(id).is_some_and(|c| c.state.is_passing()));
            if level >= 3 && !passed_check {
                return Err("level 3+ (operational) requires a passed check; documentation alone never equals complete".into());
            }
            let independent = evidence_ids
                .iter()
                .any(|id| s.evidence.get(id).is_some_and(|ev| ev.kind == "independent-verification"));
            if level >= 4 && !independent {
                return Err("level 4+ (verified) requires independent-verification evidence".into());
            }
            let id = next_id("mat", s.maturity.len());
            s.maturity.insert(
                id.clone(),
                MaturityRecord {
                    id: id.clone(),
                    discipline: discipline.clone(),
                    level,
                    evidence_ids,
                    recorded_at: now.into(),
                },
            );
            Ok((id.clone(), format!("Maturity {id} {discipline} = {level}")))
        })
    }
}
