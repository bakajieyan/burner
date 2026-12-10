use super::norm;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseChannel {
    Stable,
    Canary,
    Pinned,
}

impl ReleaseChannel {
    pub fn parse(s: &str) -> Option<Self> {
        match norm(s).as_str() {
            "stable" => Some(Self::Stable),
            "canary" => Some(Self::Canary),
            "pinned" => Some(Self::Pinned),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyLayerKind {
    Baseline,
    Team,
    Project,
    User,
}

impl PolicyLayerKind {
    pub fn parse(s: &str) -> Option<Self> {
        match norm(s).as_str() {
            "baseline" => Some(Self::Baseline),
            "team" => Some(Self::Team),
            "project" => Some(Self::Project),
            "user" => Some(Self::User),
            _ => None,
        }
    }
}

/// Policy layer. `None` leaves the upper layer's value in force.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyLayer {
    pub kind: PolicyLayerKind,
    pub version: String,
    #[serde(default)]
    pub require_all_gates: Option<bool>,
    #[serde(default)]
    pub block_on_missing_completeness: Option<bool>,
    #[serde(default)]
    pub min_review_depth: Option<u8>,
    #[serde(default)]
    pub max_review_rounds: Option<u8>,
    #[serde(default)]
    pub release_channel: Option<ReleaseChannel>,
    #[serde(default)]
    pub min_safe_version: Option<String>,
    #[serde(default)]
    pub relaxable: Vec<String>,
    #[serde(default)]
    pub verbosity: Option<String>,
}

impl PolicyLayer {
    pub fn baseline() -> Self {
        Self {
            kind: PolicyLayerKind::Baseline,
            version: "baseline-1".into(),
            require_all_gates: Some(true),
            block_on_missing_completeness: Some(true),
            min_review_depth: Some(1),
            max_review_rounds: Some(3),
            release_channel: Some(ReleaseChannel::Stable),
            min_safe_version: None,
            relaxable: vec!["max_review_rounds".into()],
            verbosity: Some("concise".into()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectivePolicy {
    pub require_all_gates: bool,
    pub block_on_missing_completeness: bool,
    pub min_review_depth: u8,
    pub max_review_rounds: u8,
    pub release_channel: ReleaseChannel,
    pub min_safe_version: Option<String>,
    pub verbosity: String,
    pub sources: BTreeMap<String, String>,
    pub conflicts: Vec<String>,
    pub control_plane_stale: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KillSwitchScope {
    Org,
    Release,
    Feature,
    Connector,
}

impl KillSwitchScope {
    pub fn parse(s: &str) -> Option<Self> {
        match norm(s).as_str() {
            "org" | "organization" => Some(Self::Org),
            "release" | "releaseversion" => Some(Self::Release),
            "feature" | "capability" => Some(Self::Feature),
            "connector" | "pipeline" => Some(Self::Connector),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KillSwitch {
    pub id: String,
    pub scope: KillSwitchScope,
    #[serde(default)]
    pub target: Option<String>,
    pub active: bool,
    pub reason: String,
    #[serde(default)]
    pub set_by: String,
    #[serde(default)]
    pub set_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlPlaneCache {
    pub configured: bool,
    pub url: Option<String>,
    pub bundle_version: String,
    pub bundle_digest: String,
    pub signature: Option<String>,
    pub signature_verified: bool,
    pub fetched_at: Option<String>,
    pub ttl_seconds: u64,
    pub last_error: Option<String>,
    pub team_layer: Option<PolicyLayer>,
    pub kill_switches: Vec<KillSwitch>,
    pub flushed_audit_seq: u64,
}

impl Default for ControlPlaneCache {
    fn default() -> Self {
        Self {
            configured: false,
            url: None,
            bundle_version: "local-baseline".into(),
            bundle_digest: String::new(),
            signature: None,
            signature_verified: false,
            fetched_at: None,
            ttl_seconds: 86_400,
            last_error: None,
            team_layer: None,
            kill_switches: Vec::new(),
            flushed_audit_seq: 0,
        }
    }
}
