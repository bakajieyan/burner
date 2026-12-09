use super::{BurnerEngine, Result};
use crate::model::*;
use crate::practices;
use crate::storage::next_id;
use serde_json::Value;
use std::collections::BTreeMap;

/// Latest practice record per `key_field` value within a practice.
pub(super) fn latest_practices<'a>(
    state: &'a BurnerState,
    practice: &str,
    key_field: &str,
) -> Vec<&'a PracticeRecord> {
    let mut latest: BTreeMap<String, &PracticeRecord> = BTreeMap::new();
    for p in state.practices.values().filter(|p| p.practice == practice) {
        let key = p.payload[key_field]
            .as_str()
            .unwrap_or_default()
            .to_string();
        latest.insert(key, p);
    }
    latest.into_values().collect()
}

impl BurnerEngine {
    pub fn record_practice(
        &self,
        practice: String,
        kind: String,
        summary: String,
        payload: Value,
    ) -> Result<String> {
        let problems = practices::validate(&practice, &payload)?;
        if !problems.is_empty() {
            return Err(problems.join("; "));
        }
        self.mutate("practice_record", |s, now| {
            let check = payload["validation_check_id"].as_str().unwrap_or_default();
            if practice == practices::CANONICAL_JSON && !s.checks.contains_key(check) {
                return Err(format!(
                    "validation_check_id {check} is not a recorded check"
                ));
            }
            let id = next_id("prac", s.practices.len());
            s.practices.insert(
                id.clone(),
                PracticeRecord {
                    id: id.clone(),
                    practice: practice.clone(),
                    kind: kind.clone(),
                    summary,
                    payload,
                    recorded_at: now.into(),
                },
            );
            Ok((id.clone(), format!("Practice {id} {practice} {kind}")))
        })
    }
}
