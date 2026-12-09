use crate::crypto::sha256_hex;
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

pub const GENESIS_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditEntry {
    pub seq: u64,
    pub timestamp: String,
    pub event: String,
    pub summary: String,
    pub prev_hash: String,
    pub hash: String,
}

impl AuditEntry {
    pub fn compute_hash(
        seq: u64,
        timestamp: &str,
        event: &str,
        summary: &str,
        prev: &str,
    ) -> String {
        sha256_hex(format!("{seq}|{timestamp}|{event}|{summary}|{prev}").as_bytes())
    }
}

const SECRET_PREFIXES: &[&str] = &[
    "sk-",
    "sk_live_",
    "sk_test_",
    "ghp_",
    "gho_",
    "ghs_",
    "ghu_",
    "github_pat_",
    "glpat-",
    "AKIA",
    "ASIA",
    "xoxb-",
    "xoxp-",
    "xoxa-",
    "AIza",
];

const SECRET_ASSIGNMENTS: &[&str] = &[
    "password=",
    "passwd=",
    "secret=",
    "token=",
    "api_key=",
    "apikey=",
    "authorization:",
];

/// Removes secret values (not just their markers) from text before it is persisted.
pub fn redact_secrets(input: &str) -> String {
    let text = redact_pem_block(input);
    let mut result = String::with_capacity(text.len());
    let mut redact_next = false;
    for token in text.split_inclusive(char::is_whitespace) {
        redact_next = redact_token(token, redact_next, &mut result);
    }
    result
}

fn redact_pem_block(input: &str) -> String {
    let mut out = input.to_string();
    let Some(start) = out.find("-----BEGIN ") else {
        return out;
    };
    let end = out[start..]
        .find("-----END ")
        .and_then(|e| {
            out[start + e + 9..]
                .find("-----")
                .map(|t| start + e + 9 + t + 5)
        })
        .unwrap_or(out.len());
    out.replace_range(start..end, "[REDACTED:pem]");
    out
}

/// Appends `token` to `result` with any secret value replaced; returns whether the
/// following token is a secret value that must be redacted.
fn redact_token(token: &str, redact_next: bool, result: &mut String) -> bool {
    let word = token.trim_end();
    let tail = &token[word.len()..];
    let lower = word.to_ascii_lowercase();
    if lower == "bearer" || lower == "basic" {
        result.push_str(token);
        return true;
    }
    if redact_next && !word.is_empty() {
        result.push_str("[REDACTED]");
        result.push_str(tail);
        return false;
    }
    let stripped = word.trim_start_matches(|c: char| !c.is_ascii_alphanumeric());
    if SECRET_PREFIXES
        .iter()
        .any(|p| stripped.starts_with(p) && stripped.len() >= p.len() + 8)
    {
        result.push_str("[REDACTED]");
        result.push_str(tail);
        return redact_next;
    }
    let Some(key) = SECRET_ASSIGNMENTS.iter().find(|k| lower.contains(*k)) else {
        result.push_str(token);
        return redact_next;
    };
    let at = lower.find(key).unwrap() + key.len();
    result.push_str(&word[..at]);
    let value_inline = word.len() > at;
    if value_inline {
        result.push_str("[REDACTED]");
    }
    result.push_str(tail);
    redact_next || !value_inline
}

pub fn append_audit_entry(
    audit_path: &Path,
    timestamp: String,
    event: &str,
    summary: &str,
) -> std::io::Result<AuditEntry> {
    if let Some(parent) = audit_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let (last_seq, prev_hash) = read_last_chain_tip(audit_path)?;
    let seq = last_seq + 1;
    let summary = redact_secrets(summary);
    let hash = AuditEntry::compute_hash(seq, &timestamp, event, &summary, &prev_hash);
    let entry = AuditEntry {
        seq,
        timestamp,
        event: event.to_string(),
        summary,
        prev_hash,
        hash,
    };
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(audit_path)?;
    let line = serde_json::to_string(&entry).map_err(std::io::Error::other)?;
    writeln!(file, "{line}")?;
    file.sync_all()?;
    Ok(entry)
}

pub fn read_all(audit_path: &Path) -> std::io::Result<Vec<AuditEntry>> {
    if !audit_path.exists() {
        return Ok(Vec::new());
    }
    let reader = BufReader::new(fs::File::open(audit_path)?);
    reader
        .lines()
        .filter(|line| !line.as_ref().is_ok_and(|l| l.trim().is_empty()))
        .map(|line| {
            serde_json::from_str(&line?)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
        })
        .collect()
}

pub fn read_last_chain_tip(audit_path: &Path) -> std::io::Result<(u64, String)> {
    Ok(match read_all(audit_path)?.pop() {
        Some(e) => (e.seq, e.hash),
        None => (0, GENESIS_HASH.to_string()),
    })
}

pub fn read_audit_tail(audit_path: &Path, limit: usize) -> std::io::Result<Vec<AuditEntry>> {
    let mut all = read_all(audit_path)?;
    let keep = all.len().saturating_sub(limit);
    Ok(all.split_off(keep))
}

/// Returns the first broken sequence number, or `None` when the chain is intact.
pub fn verify_chain(entries: &[AuditEntry]) -> Option<u64> {
    let prev_hashes = std::iter::once(GENESIS_HASH).chain(entries.iter().map(|e| e.hash.as_str()));
    entries
        .iter()
        .zip(prev_hashes)
        .zip(1u64..)
        .find(|((e, prev), seq)| !links_to(e, *seq, prev))
        .map(|(_, seq)| seq)
}

fn links_to(e: &AuditEntry, expected_seq: u64, prev_hash: &str) -> bool {
    let recomputed =
        AuditEntry::compute_hash(e.seq, &e.timestamp, &e.event, &e.summary, &e.prev_hash);
    e.seq == expected_seq && e.prev_hash == prev_hash && recomputed == e.hash
}

pub fn verify_audit_chain(audit_path: &Path) -> std::io::Result<bool> {
    match read_all(audit_path) {
        Ok(entries) => Ok(verify_chain(&entries).is_none()),
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => Ok(false),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_values_not_only_markers() {
        let r = redact_secrets("use ghp_abcdefghijklmnop1234 and Bearer abc.def token=xyz123");
        assert!(!r.contains("abcdefghijklmnop1234"));
        assert!(!r.contains("abc.def"));
        assert!(!r.contains("xyz123"));
        assert!(r.contains("[REDACTED]"));
        let pem = redact_secrets(
            "k: -----BEGIN RSA PRIVATE KEY-----\nMIIE\n-----END RSA PRIVATE KEY----- done",
        );
        assert!(!pem.contains("MIIE"));
        assert!(pem.ends_with(" done"));
        assert_eq!(redact_secrets("plain words stay"), "plain words stay");
    }

    #[test]
    fn redacts_values_in_following_tokens() {
        assert_eq!(
            redact_secrets("password= hunter2 ok"),
            "password= [REDACTED] ok"
        );
        assert_eq!(
            redact_secrets("authorization:  Basic abc"),
            "authorization:  Basic [REDACTED]"
        );
    }

    #[test]
    fn reports_first_broken_link() {
        let link = |seq: u64, prev: &str| AuditEntry {
            seq,
            timestamp: "t".into(),
            event: "e".into(),
            summary: "s".into(),
            prev_hash: prev.into(),
            hash: AuditEntry::compute_hash(seq, "t", "e", "s", prev),
        };
        let first = link(1, GENESIS_HASH);
        let second = link(2, &first.hash);
        assert_eq!(verify_chain(&[first.clone(), second]), None);
        assert_eq!(
            verify_chain(&[first.clone(), link(2, GENESIS_HASH)]),
            Some(2)
        );
        assert_eq!(
            verify_chain(&[first.clone(), link(3, &first.hash)]),
            Some(2)
        );
    }

    #[test]
    fn detects_tampering() {
        let dir = std::env::temp_dir().join(format!("burner_audit_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("audit.jsonl");
        for i in 0..3 {
            append_audit_entry(&path, format!("t{i}"), "ev", "s").unwrap();
        }
        assert!(verify_audit_chain(&path).unwrap());
        let text = fs::read_to_string(&path)
            .unwrap()
            .replacen("\"s\"", "\"x\"", 1);
        fs::write(&path, text).unwrap();
        assert!(!verify_audit_chain(&path).unwrap());
        let _ = fs::remove_dir_all(&dir);
    }
}
