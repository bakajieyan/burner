use super::{e, BurnerEngine, Result};
use crate::audit::{read_all, read_audit_tail, verify_chain, AuditEntry};
use crate::docs::{self, DocsReport};
use crate::time::now_rfc3339;
use std::collections::BTreeMap;

impl BurnerEngine {
    pub fn docs_validate(&self) -> DocsReport {
        docs::validate(self.root())
    }

    pub fn docs_scaffold(&self) -> Result<Vec<String>> {
        let created = docs::scaffold(self.root()).map_err(e)?;
        self.audit(
            &now_rfc3339(),
            "docs_scaffold",
            &format!("Scaffolded {} stub document(s)", created.len()),
        )?;
        Ok(created)
    }

    pub fn audit_tail(&self, limit: usize) -> Result<(bool, Vec<AuditEntry>)> {
        let entries = read_all(&self.storage.audit_path()).map_err(e)?;
        let valid = verify_chain(&entries).is_none();
        let tail = read_audit_tail(&self.storage.audit_path(), limit).map_err(e)?;
        Ok((valid, tail))
    }

    pub fn guard_report(&self) -> Result<BTreeMap<String, usize>> {
        let mut counts = BTreeMap::new();
        for ev in self.storage.read_guard_events().map_err(e)? {
            *counts.entry(ev.guard_id).or_insert(0) += 1;
        }
        Ok(counts)
    }

    pub fn read_blob(&self, sha256: &str) -> Result<String> {
        self.storage
            .read_blob(sha256)
            .map(|b| String::from_utf8_lossy(&b).to_string())
            .map_err(e)
    }
}
