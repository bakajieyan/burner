use super::{non_empty, require_known, BurnerEngine, Result};
use crate::crypto::sha256_hex;
use crate::docs::STUB_MARKER;
use crate::model::*;
use crate::storage::next_id;
use std::fs;

fn markdown_doc_status(normalized: &str, bytes: &[u8]) -> Result<Option<DocLifecycleStatus>> {
    if !normalized.ends_with(".md") {
        return Ok(None);
    }
    let text = String::from_utf8_lossy(bytes);
    if text.contains(STUB_MARKER) {
        return Err(format!(
            "{normalized} is still a burner stub; write the content before registering it"
        ));
    }
    let status = DocLifecycleStatus::detect(&text);
    if status.is_none() && normalized.starts_with("docs/") {
        return Err(format!(
            "{normalized} has no 'Lifecycle status:' label (one of: current implementation, approved architecture, proposed future architecture, experimental behavior, deprecated behavior)"
        ));
    }
    Ok(status)
}

impl BurnerEngine {
    pub fn default_gate_for_kind(kind: &str) -> Option<GateId> {
        GateId::ALL
            .into_iter()
            .find(|g| g.required_artifact_kinds().contains(&kind))
    }

    fn ensure_artifact_in_slug(&self, slug: &str, normalized: &str, gate: GateId) -> Result<()> {
        let prefix = format!("{slug}/");
        if normalized.starts_with(&prefix) {
            return Ok(());
        }
        let err = format!("{normalized}: all artifacts must live under {prefix}");
        self.guard("path_guard", Some(gate), &err);
        Err(err)
    }

    /// Registers an artifact after verifying it exists and computing its SHA-256 digest.
    pub fn register_artifact(
        &self,
        path: String,
        kind: String,
        gate: Option<GateId>,
    ) -> Result<ArtifactRecord> {
        non_empty("kind", &kind)?;
        let gate = gate
            .or_else(|| Self::default_gate_for_kind(&kind))
            .ok_or_else(|| {
                format!("kind {kind} is not in the artifact register; pass gate explicitly")
            })?;
        let (normalized, bytes) = self.read_artifact(&path, gate)?;
        let doc_status = markdown_doc_status(&normalized, &bytes)?;
        let digest = sha256_hex(&bytes);
        let commit = self.head();
        self.mutate("artifact_register", |s, now| {
            self.ensure_artifact_in_slug(&s.change_id, &normalized, gate)?;
            let id = next_id("art", s.artifacts.len());
            s.artifacts
                .values_mut()
                .filter(|p| p.gate == gate && p.path == normalized && p.superseded_by.is_none())
                .for_each(|p| p.superseded_by = Some(id.clone()));
            let record = ArtifactRecord {
                id: id.clone(),
                path: normalized.clone(),
                kind: kind.clone(),
                phase: gate.phase(),
                gate,
                sha256: digest,
                size_bytes: bytes.len() as u64,
                doc_status,
                commit,
                registered_at: now.into(),
                superseded_by: None,
            };
            s.artifacts.insert(id.clone(), record.clone());
            let summary = format!(
                "Registered {id} {kind} ({normalized}) for {}",
                gate.as_str()
            );
            Ok((record, summary))
        })
    }

    /// Paths that do not resolve inside the workspace are recorded as a path guard event.
    fn read_artifact(&self, path: &str, gate: GateId) -> Result<(String, Vec<u8>)> {
        let (full, normalized) = self
            .storage
            .resolve_workspace_file(path)
            .inspect_err(|err| {
                self.guard("path_guard", Some(gate), err);
            })?;
        let bytes = fs::read(&full).map_err(|err| {
            format!("artifact {normalized} does not exist or is unreadable: {err}")
        })?;
        Ok((normalized, bytes))
    }

    pub fn record_evidence(
        &self,
        gate: GateId,
        kind: String,
        summary: String,
        artifact_ids: Vec<String>,
        check_ids: Vec<String>,
        payload: Option<String>,
    ) -> Result<String> {
        non_empty("kind", &kind)?;
        non_empty("summary", &summary)?;
        let payload_blob_sha256 = self.redacted_blob(payload.as_deref())?;
        self.mutate("evidence_record", |s, now| {
            require_known(&artifact_ids, |id| s.artifacts.contains_key(id), "artifact")?;
            require_known(&check_ids, |id| s.checks.contains_key(id), "check")?;
            let id = next_id("ev", s.evidence.len());
            s.evidence.insert(
                id.clone(),
                EvidenceRecord {
                    id: id.clone(),
                    gate,
                    kind: kind.clone(),
                    summary,
                    artifact_ids,
                    check_ids,
                    payload_blob_sha256,
                    recorded_at: now.into(),
                },
            );
            Ok((
                id.clone(),
                format!("Evidence {id} {kind} for {}", gate.as_str()),
            ))
        })
    }
}
