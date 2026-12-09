use super::{
    active_kill_switches, e, estimate_tokens, non_empty, require_known, BurnerEngine, Result,
    TRACKER_STATUS_TOKENS,
};
use crate::audit::redact_secrets;
use crate::model::*;
use crate::storage::next_id;
use crate::time::now_rfc3339;
use std::collections::BTreeMap;

const REPOSITORY_FIELDS: &[&str] = &[
    "status",
    "gate",
    "gates",
    "evidence",
    "checks",
    "approval",
    "approvals",
    "phase",
    "findings",
];
const TRACKER_FIELDS: &[&str] = &["assignee", "priority", "due_date", "sprint", "labels"];

impl BurnerEngine {
    pub fn link_tracker(
        &self,
        tracker: String,
        external_id: String,
        url: Option<String>,
    ) -> Result<String> {
        non_empty("tracker", &tracker)?;
        non_empty("external_id", &external_id)?;
        self.mutate("tracker_link", |s, now| {
            let id = next_id("trk", s.tracker_links.len());
            let repository = REPOSITORY_FIELDS.iter().map(|f| (f, "repository"));
            let tracker_owned = TRACKER_FIELDS.iter().map(|f| (f, "tracker"));
            let authority: BTreeMap<String, String> = repository
                .chain(tracker_owned)
                .map(|(f, owner)| (f.to_string(), owner.to_string()))
                .collect();
            s.tracker_links.insert(
                id.clone(),
                TrackerLink {
                    id: id.clone(),
                    tracker: tracker.clone(),
                    external_id,
                    url,
                    field_authority: authority,
                    untrusted_input: true,
                    planning_fields: BTreeMap::new(),
                    recorded_at: now.into(),
                },
            );
            Ok((id.clone(), format!("Tracker link {id} ({tracker})")))
        })
    }

    /// Accepts tracker planning fields; engineering-state fields are refused and recorded as conflicts.
    pub fn tracker_intake(
        &self,
        link_id: &str,
        fields: BTreeMap<String, String>,
    ) -> Result<(usize, usize)> {
        self.mutate("tracker_intake", |s, now| {
            let link = s
                .tracker_links
                .get_mut(link_id)
                .ok_or_else(|| format!("unknown tracker link {link_id}"))?;
            let (planning, refused): (Vec<_>, Vec<_>) =
                fields.into_iter().partition(|(field, _)| {
                    link.field_authority.get(field).map(String::as_str) == Some("tracker")
                });
            let accepted = planning.len();
            let redacted = planning.into_iter().map(|(f, v)| (f, redact_secrets(&v)));
            link.planning_fields.extend(redacted);
            let conflicts: Vec<TrackerConflict> = refused
                .into_iter()
                .map(|(field, _)| TrackerConflict {
                    tracker_link_id: link_id.into(),
                    field,
                    resolution:
                        "repository is authoritative; tracker value ignored and never authorizes"
                            .into(),
                    at: now.into(),
                })
                .collect();
            let rejected = conflicts.len();
            s.tracker_conflicts.extend(conflicts);
            Ok((
                (accepted, rejected),
                format!("Tracker intake {link_id}: {accepted} accepted, {rejected} conflicts"),
            ))
        })
    }

    /// Idempotent outbound sync; returns the key and whether it was newly queued.
    pub fn tracker_sync(
        &self,
        link_id: &str,
        artifact_id: &str,
        revision: Option<String>,
        summary: &str,
        evidence_ids: Vec<String>,
    ) -> Result<(String, bool)> {
        if estimate_tokens(summary) > TRACKER_STATUS_TOKENS {
            return Err(format!("tracker status must be {TRACKER_STATUS_TOKENS} tokens or fewer; link evidence ids instead of pasting logs"));
        }
        let state = self.state()?;
        let link = state
            .tracker_links
            .get(link_id)
            .ok_or_else(|| format!("unknown tracker link {link_id}"))?;
        if !state.knows_id(artifact_id) {
            return Err(format!("unknown artifact id {artifact_id}"));
        }
        require_known(&evidence_ids, |id| state.knows_id(id), "evidence")?;
        self.refuse_stopped_connector(&state, &link.tracker)?;
        let revision = revision.unwrap_or_else(|| self.head());
        let key = format!("{artifact_id}+{revision}");
        let item = TrackerSyncOutboxItem {
            idempotency_key: key.clone(),
            tracker_link_id: link_id.into(),
            tracker: link.tracker.clone(),
            artifact_id: artifact_id.into(),
            revision,
            summary: redact_secrets(summary),
            evidence_ids,
            created_at: now_rfc3339(),
        };
        let created = self.storage.write_outbox_item(&item).map_err(e)?;
        self.audit(
            &now_rfc3339(),
            "tracker_sync",
            &format!(
                "Outbox {key} {}",
                if created { "queued" } else { "duplicate" }
            ),
        )?;
        Ok((key, created))
    }

    fn refuse_stopped_connector(&self, state: &BurnerState, tracker: &str) -> Result<()> {
        let Some(ks) = active_kill_switches(state).into_iter().find(|k| {
            k.scope == KillSwitchScope::Connector
                && k.target.as_deref().is_none_or(|t| t == tracker)
        }) else {
            return Ok(());
        };
        let reason = format!("connector kill switch {} stops {tracker} sync", ks.id);
        self.guard("kill_switch", None, &reason);
        Err(reason)
    }
}
