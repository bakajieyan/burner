use super::{active_kill_switches, control_plane_stale, e, BurnerEngine, Result};
use crate::audit::read_all;
use crate::crypto::{ct_eq, hmac_sha256_hex, sha256_hex};
use crate::http;
use crate::model::*;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct SyncOutcome {
    pub mode: &'static str,
    pub bundle_version: String,
    pub signature_verified: bool,
    pub kill_switches_active: usize,
    pub audit_flushed: u64,
    pub tracker_flushed: usize,
    pub error: Option<String>,
}

struct VerifiedBundle {
    version: String,
    digest: String,
    signature: Option<String>,
    verified: bool,
    team_layer: Option<PolicyLayer>,
    kill_switches: Vec<KillSwitch>,
}

fn optional_field<T: DeserializeOwned>(payload: &Value, key: &str) -> Result<Option<T>> {
    match payload.get(key) {
        Some(v) if !v.is_null() => serde_json::from_value(v.clone())
            .map(Some)
            .map_err(|err| format!("{key}: {err}")),
        _ => Ok(None),
    }
}

fn apply_fetch(
    cp: &mut ControlPlaneCache,
    fetched: Result<VerifiedBundle>,
    now: &str,
    accepted_through: u64,
) {
    let bundle = match fetched {
        Ok(bundle) => bundle,
        Err(err) => {
            cp.last_error = Some(err);
            return;
        }
    };
    cp.bundle_version = bundle.version;
    cp.bundle_digest = bundle.digest;
    cp.signature = bundle.signature;
    cp.signature_verified = bundle.verified;
    cp.team_layer = bundle.team_layer;
    cp.kill_switches = bundle.kill_switches;
    cp.fetched_at = Some(now.into());
    cp.last_error = None;
    cp.flushed_audit_seq = cp.flushed_audit_seq.max(accepted_through);
}

fn sync_mode(state: &BurnerState) -> &'static str {
    if state.control_plane.last_error.is_none() {
        "reachable"
    } else if control_plane_stale(state) {
        "unreachable_cache_expired"
    } else {
        "unreachable_cache_valid"
    }
}

impl BurnerEngine {
    /// Degraded-mode-aware control-plane sync.
    pub fn sync_control_plane(&self) -> Result<SyncOutcome> {
        let Some(url) = self.control_plane_url.clone() else {
            return self.sync_local();
        };
        let fetched = self.fetch_bundle(&url);
        let before = self.state()?.control_plane.flushed_audit_seq;
        let (accepted_through, tracker_flushed) = if fetched.is_ok() {
            (self.flush_audit(&url)?, self.flush_tracker_outbox(&url)?)
        } else {
            (before, 0)
        };
        let flushed = accepted_through.saturating_sub(before);
        self.mutate("control_plane_sync", |s, now| {
            s.control_plane.configured = true;
            s.control_plane.url = Some(url.clone());
            apply_fetch(&mut s.control_plane, fetched, now, accepted_through);
            let mode = sync_mode(s);
            let outcome = SyncOutcome {
                mode,
                bundle_version: s.control_plane.bundle_version.clone(),
                signature_verified: s.control_plane.signature_verified,
                kill_switches_active: active_kill_switches(s).len(),
                audit_flushed: flushed,
                tracker_flushed,
                error: s.control_plane.last_error.clone(),
            };
            Ok((outcome, format!("Control plane sync: {mode}")))
        })
    }

    fn sync_local(&self) -> Result<SyncOutcome> {
        self.mutate("control_plane_sync", |s, _| {
            s.control_plane.configured = false;
            Ok((
                (),
                "No control plane configured; local operation under repository policy".into(),
            ))
        })?;
        Ok(SyncOutcome {
            mode: "local",
            bundle_version: "local-baseline".into(),
            signature_verified: false,
            kill_switches_active: 0,
            audit_flushed: 0,
            tracker_flushed: 0,
            error: None,
        })
    }

    fn fetch_bundle(&self, url: &str) -> Result<VerifiedBundle> {
        let project = &self.project;
        let response = http::request(
            "GET",
            &format!("{url}/v1/bundle?project={project}"),
            None,
            None,
        )?;
        if response.status != 200 {
            return Err(format!("bundle request returned HTTP {}", response.status));
        }
        self.verify_bundle(&response.body)
    }

    fn verify_bundle(&self, body: &str) -> Result<VerifiedBundle> {
        let envelope: Value =
            serde_json::from_str(body).map_err(|err| format!("bundle is not JSON: {err}"))?;
        let payload = envelope["payload"]
            .as_str()
            .ok_or("bundle has no payload")?;
        let digest = envelope["digest"].as_str().ok_or("bundle has no digest")?;
        if !ct_eq(&sha256_hex(payload.as_bytes()), digest) {
            return Err("bundle digest mismatch; cached policy kept".into());
        }
        let signature = envelope["signature"].as_str().map(str::to_string);
        let verified = self.signature_verified(digest, signature.as_deref())?;
        let p: Value = serde_json::from_str(payload)
            .map_err(|err| format!("bundle payload is not JSON: {err}"))?;
        let team_layer = optional_field::<PolicyLayer>(&p, "team_layer")?.map(|mut l| {
            l.kind = PolicyLayerKind::Team;
            l
        });
        let kill_switches = optional_field(&p, "kill_switches")?.unwrap_or_default();
        Ok(VerifiedBundle {
            version: p["version"].to_string().trim_matches('"').to_string(),
            digest: digest.into(),
            signature,
            verified,
            team_layer,
            kill_switches,
        })
    }

    fn signature_verified(&self, digest: &str, signature: Option<&str>) -> Result<bool> {
        match (&self.pinned_key, signature) {
            (Some(key), Some(sig))
                if ct_eq(&hmac_sha256_hex(key.as_bytes(), digest.as_bytes()), sig) =>
            {
                Ok(true)
            }
            (Some(_), Some(_)) => {
                Err("bundle signature does not match the pinned organization key".into())
            }
            (Some(_), None) => Err("bundle is unsigned but an organization key is pinned".into()),
            (None, _) => Ok(false),
        }
    }

    /// Uploads metadata only (sequence, event, hashes, time); summaries never leave the repository.
    /// Returns the highest sequence the control plane has accepted.
    fn flush_audit(&self, url: &str) -> Result<u64> {
        let state = self.state()?;
        let already = state.control_plane.flushed_audit_seq;
        let entries = read_all(&self.storage.audit_path()).map_err(e)?;
        let pending: Vec<Value> = entries
            .iter()
            .filter(|en| en.seq > already)
            .map(|en| json!({"seq": en.seq, "timestamp": en.timestamp, "event": en.event, "prev_hash": en.prev_hash, "hash": en.hash}))
            .collect();
        if pending.is_empty() {
            return Ok(already);
        }
        let body = json!({"project": self.project, "records": pending}).to_string();
        Ok(
            http::request("POST", &format!("{url}/v1/audit/ingest"), None, Some(&body))
                .ok()
                .and_then(|r| serde_json::from_str::<Value>(&r.body).ok())
                .and_then(|v| v["accepted_through"].as_u64())
                .unwrap_or(already),
        )
    }

    fn flush_tracker_outbox(&self, url: &str) -> Result<usize> {
        let state = self.state()?;
        let blocked: Vec<String> = active_kill_switches(&state)
            .into_iter()
            .filter(|k| k.scope == KillSwitchScope::Connector)
            .map(|k| k.target.clone().unwrap_or_default())
            .collect();
        let sent_dir = self.storage.outbox_dir().join("sent");
        let items = self.storage.outbox_items().map_err(e)?;
        let mut sent = 0;
        for item in items
            .iter()
            .filter(|item| !blocked.iter().any(|t| t.is_empty() || *t == item.tracker))
        {
            sent += usize::from(self.send_outbox_item(url, item, &sent_dir)?);
        }
        Ok(sent)
    }

    /// Returns whether the control plane accepted the item; accepted items move to `sent_dir`.
    fn send_outbox_item(
        &self,
        url: &str,
        item: &TrackerSyncOutboxItem,
        sent_dir: &Path,
    ) -> Result<bool> {
        let body = json!({"project": self.project, "item": item}).to_string();
        let accepted = http::request("POST", &format!("{url}/v1/tracker/sync"), None, Some(&body))
            .is_ok_and(|r| r.status == 200);
        if !accepted {
            return Ok(false);
        }
        fs::create_dir_all(sent_dir).map_err(e)?;
        let name = format!(
            "{}.json",
            &sha256_hex(item.idempotency_key.as_bytes())[..32]
        );
        let _ = fs::rename(self.storage.outbox_dir().join(&name), sent_dir.join(&name));
        Ok(true)
    }
}
