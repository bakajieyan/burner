use super::{parse_semver, BurnerEngine, Result};
use crate::model::*;
use crate::time::{parse_rfc3339, unix_now};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_REVIEW_ROUNDS_CEILING: u8 = 10;
const NEVER_RELAXABLE: &[&str] = &["require_all_gates", "block_on_missing_completeness"];
const BASELINE_FIELDS: &[&str] = &[
    "require_all_gates",
    "block_on_missing_completeness",
    "min_review_depth",
    "max_review_rounds",
    "release_channel",
    "verbosity",
];

fn layer_source(layer: &PolicyLayer) -> String {
    format!("{:?}@{}", layer.kind, layer.version).to_lowercase()
}

struct PolicyMerge {
    eff: EffectivePolicy,
    relaxable: BTreeSet<String>,
    channel_set_by: Option<PolicyLayerKind>,
}

impl PolicyMerge {
    fn from_baseline(base: &PolicyLayer, control_plane_stale: bool) -> Self {
        let source = layer_source(base);
        let eff = EffectivePolicy {
            require_all_gates: true,
            block_on_missing_completeness: true,
            min_review_depth: base.min_review_depth.unwrap_or(1),
            max_review_rounds: base.max_review_rounds.unwrap_or(3),
            release_channel: base.release_channel.unwrap_or(ReleaseChannel::Stable),
            min_safe_version: None,
            verbosity: base.verbosity.clone().unwrap_or_default(),
            sources: BASELINE_FIELDS
                .iter()
                .map(|f| (f.to_string(), source.clone()))
                .collect::<BTreeMap<_, _>>(),
            conflicts: Vec::new(),
            control_plane_stale,
        };
        Self {
            eff,
            relaxable: base.relaxable.iter().cloned().collect(),
            channel_set_by: None,
        }
    }

    fn apply(&mut self, layer: &PolicyLayer) {
        let s = layer_source(layer);
        if let Some(v) = &layer.verbosity {
            self.eff.verbosity = v.clone();
            self.eff.sources.insert("verbosity".into(), s.clone());
        }
        if layer.kind == PolicyLayerKind::User {
            self.refuse_user_policy(layer, &s);
            return;
        }
        self.refuse_mandatory_relaxation(layer, &s);
        self.apply_min_review_depth(layer.min_review_depth, &s);
        self.apply_max_review_rounds(layer.max_review_rounds, &s);
        self.apply_release_channel(layer, &s);
        self.apply_min_safe_version(layer.min_safe_version.as_ref(), &s);
        let relaxed = layer
            .relaxable
            .iter()
            .filter(|r| !NEVER_RELAXABLE.contains(&r.as_str()));
        self.relaxable.extend(relaxed.cloned());
    }

    fn refuse_user_policy(&mut self, layer: &PolicyLayer, s: &str) {
        let policy_fields = [
            layer.require_all_gates.is_some(),
            layer.block_on_missing_completeness.is_some(),
            layer.min_review_depth.is_some(),
            layer.max_review_rounds.is_some(),
            layer.release_channel.is_some(),
            layer.min_safe_version.is_some(),
        ];
        if policy_fields.iter().any(|b| *b) {
            self.eff
                .conflicts
                .push(format!("{s}: user preferences cannot set policy; ignored"));
        }
    }

    fn refuse_mandatory_relaxation(&mut self, layer: &PolicyLayer, s: &str) {
        let refused = [
            ("require_all_gates", layer.require_all_gates),
            (
                "block_on_missing_completeness",
                layer.block_on_missing_completeness,
            ),
        ]
        .into_iter()
        .filter(|(_, value)| *value == Some(false))
        .map(|(field, _)| format!("{s}: {field} is mandatory and never relaxable; kept true"));
        self.eff.conflicts.extend(refused);
    }

    fn apply_min_review_depth(&mut self, value: Option<u8>, s: &str) {
        let Some(v) = value else { return };
        if v >= self.eff.min_review_depth || self.relaxable.contains("min_review_depth") {
            self.eff.min_review_depth = v.max(1);
            self.eff.sources.insert("min_review_depth".into(), s.into());
        } else {
            self.eff.conflicts.push(format!(
                "{s}: min_review_depth {v} would relax; stricter value kept"
            ));
        }
    }

    fn apply_max_review_rounds(&mut self, value: Option<u8>, s: &str) {
        let Some(v) = value else { return };
        let v = v.clamp(1, MAX_REVIEW_ROUNDS_CEILING);
        if v <= self.eff.max_review_rounds || self.relaxable.contains("max_review_rounds") {
            self.eff.max_review_rounds = v;
            self.eff
                .sources
                .insert("max_review_rounds".into(), s.into());
        } else {
            self.eff.conflicts.push(format!(
                "{s}: max_review_rounds {v} would relax; stricter value kept"
            ));
        }
    }

    fn apply_release_channel(&mut self, layer: &PolicyLayer, s: &str) {
        let Some(ch) = layer.release_channel else {
            return;
        };
        let team_assigned = self.channel_set_by == Some(PolicyLayerKind::Team)
            && layer.kind == PolicyLayerKind::Project
            && ch != self.eff.release_channel;
        if team_assigned {
            self.eff.conflicts.push(format!(
                "{s}: release channel is assigned by the team layer; {ch:?} ignored"
            ));
            return;
        }
        self.eff.release_channel = ch;
        self.channel_set_by = Some(layer.kind);
        self.eff.sources.insert("release_channel".into(), s.into());
    }

    fn apply_min_safe_version(&mut self, value: Option<&String>, s: &str) {
        let Some(v) = value else { return };
        let Some(new) = parse_semver(v) else {
            self.eff
                .conflicts
                .push(format!("{s}: min_safe_version {v} is not semver; ignored"));
            return;
        };
        let stricter = self
            .eff
            .min_safe_version
            .as_deref()
            .is_none_or(|cur| parse_semver(cur).is_none_or(|c| new > c));
        if stricter {
            self.eff.min_safe_version = Some(v.clone());
            self.eff.sources.insert("min_safe_version".into(), s.into());
        }
    }
}

/// Tighten-only merge over baseline, team, project and user layers.
pub fn merge_policy(layers: &[&PolicyLayer], control_plane_stale: bool) -> EffectivePolicy {
    let mut merge = PolicyMerge::from_baseline(&PolicyLayer::baseline(), control_plane_stale);
    layers
        .iter()
        .filter(|l| l.kind != PolicyLayerKind::Baseline)
        .for_each(|l| merge.apply(l));
    merge.eff
}

pub fn control_plane_stale(state: &BurnerState) -> bool {
    let cp = &state.control_plane;
    if !cp.configured {
        return false;
    }
    match cp.fetched_at.as_deref().and_then(parse_rfc3339) {
        Some(t) => unix_now() - t > cp.ttl_seconds as i64,
        None => true,
    }
}

/// Cached kill switches are honored regardless of cache age.
pub fn active_kill_switches(state: &BurnerState) -> Vec<&KillSwitch> {
    state
        .control_plane
        .kill_switches
        .iter()
        .filter(|k| k.active)
        .collect()
}

pub fn effective_policy(state: &BurnerState) -> EffectivePolicy {
    let stale = control_plane_stale(state);
    let team = state.control_plane.team_layer.as_ref().filter(|_| !stale);
    let local = ["project", "user"]
        .into_iter()
        .filter_map(|key| state.policy_layers.get(key));
    let layers: Vec<&PolicyLayer> = team.into_iter().chain(local).collect();
    merge_policy(&layers, stale)
}

impl BurnerEngine {
    /// Stores a project or user layer. Baseline is immutable; team policy arrives via the control plane.
    pub fn set_policy_layer(&self, mut layer: PolicyLayer) -> Result<EffectivePolicy> {
        match layer.kind {
            PolicyLayerKind::Baseline => {
                return Err("the mandatory baseline is non-overridable".into())
            }
            PolicyLayerKind::Team => {
                return Err("team policy is distributed as a signed control-plane bundle".into())
            }
            PolicyLayerKind::User => {
                layer = PolicyLayer {
                    kind: PolicyLayerKind::User,
                    version: layer.version,
                    verbosity: layer.verbosity,
                    require_all_gates: None,
                    block_on_missing_completeness: None,
                    min_review_depth: None,
                    max_review_rounds: None,
                    release_channel: None,
                    min_safe_version: None,
                    relaxable: Vec::new(),
                };
            }
            PolicyLayerKind::Project => {}
        }
        if layer.version.trim().is_empty() {
            layer.version = "1".into();
        }
        self.mutate("policy_layer_set", |s, _| {
            let key = format!("{:?}", layer.kind).to_lowercase();
            s.policy_layers.insert(key.clone(), layer);
            Ok((effective_policy(s), format!("Policy layer {key} updated")))
        })
    }

    pub fn effective_policy(&self) -> Result<EffectivePolicy> {
        Ok(effective_policy(&self.state()?))
    }

    pub fn check_kill_switches(&self) -> Result<Vec<KillSwitch>> {
        Ok(active_kill_switches(&self.state()?)
            .into_iter()
            .cloned()
            .collect())
    }
}
