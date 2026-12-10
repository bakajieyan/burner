use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Work-tracker link; tracker content is untrusted data and never authorizes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackerLink {
    pub id: String,
    pub tracker: String,
    pub external_id: String,
    pub url: Option<String>,
    pub field_authority: BTreeMap<String, String>,
    pub untrusted_input: bool,
    #[serde(default)]
    pub planning_fields: BTreeMap<String, String>,
    pub recorded_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackerSyncOutboxItem {
    pub idempotency_key: String,
    pub tracker_link_id: String,
    pub tracker: String,
    pub artifact_id: String,
    pub revision: String,
    pub summary: String,
    pub evidence_ids: Vec<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackerConflict {
    pub tracker_link_id: String,
    pub field: String,
    pub resolution: String,
    pub at: String,
}
