use burner_core::audit::GENESIS_HASH;
use burner_core::crypto::sha256_hex;
use burner_core::time::now_rfc3339;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IngestedRecord {
    pub seq: u64,
    pub timestamp: String,
    pub event: String,
    pub prev_hash: String,
    pub hash: String,
    pub server_prev: String,
    pub server_hash: String,
    pub received_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Project {
    pub policy_version: u64,
    pub team_layer: Option<Value>,
    pub audit: Vec<IngestedRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminEntry {
    pub seq: u64,
    pub at: String,
    pub action: String,
    pub detail: String,
    pub prev_hash: String,
    pub hash: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Db {
    pub projects: BTreeMap<String, Project>,
    pub kill_switches: BTreeMap<String, Value>,
    pub tracker_items: BTreeMap<String, Value>,
    pub admin_log: Vec<AdminEntry>,
}

impl Db {
    pub fn load(dir: &Path) -> Db {
        fs::read_to_string(dir.join("db.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        fs::create_dir_all(dir)?;
        let tmp = dir.join("db.json.tmp");
        fs::write(
            &tmp,
            serde_json::to_string_pretty(self).map_err(std::io::Error::other)?,
        )?;
        fs::rename(tmp, dir.join("db.json"))
    }

    pub fn admin(&mut self, action: &str, detail: String) {
        let seq = self.admin_log.len() as u64 + 1;
        let prev = self
            .admin_log
            .last()
            .map(|e| e.hash.clone())
            .unwrap_or_else(|| GENESIS_HASH.into());
        let at = now_rfc3339();
        let hash = sha256_hex(format!("{seq}|{at}|{action}|{detail}|{prev}").as_bytes());
        self.admin_log.push(AdminEntry {
            seq,
            at,
            action: action.into(),
            detail,
            prev_hash: prev,
            hash,
        });
    }
}
