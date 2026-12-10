use crate::http::{err, ok, Request, Response};
use crate::routes::{auditor_or_admin, valid_project};
use crate::store::{Db, IngestedRecord, Project};
use crate::Config;
use burner_core::audit::GENESIS_HASH;
use burner_core::crypto::sha256_hex;
use burner_core::time::now_rfc3339;
use serde_json::{json, Value};

const AUDIT_FIELDS: &[&str] = &["seq", "timestamp", "event", "prev_hash", "hash"];

pub fn ingest(_cfg: &Config, db: &mut Db, _req: &Request, body: &Value) -> (Response, bool) {
    match ingest_records(db, body) {
        Ok(resp) => (resp, true),
        Err(resp) => (resp, false),
    }
}

pub fn verify(cfg: &Config, db: &mut Db, req: &Request, _body: &Value) -> (Response, bool) {
    if !auditor_or_admin(cfg, req) {
        return (err(403, "auditor or admin token required"), false);
    }
    let project = req.query.get("project").cloned().unwrap_or_default();
    let p = db.projects.get(&project).cloned().unwrap_or_default();
    (
        ok(
            json!({"project": project, "records": p.audit.len(), "valid": verify_project_chain(&p, &project)}),
        ),
        false,
    )
}

fn ingest_records(db: &mut Db, body: &Value) -> Result<Response, Response> {
    let project = body["project"].as_str().unwrap_or_default();
    if !valid_project(project) {
        return Err(err(400, "invalid project"));
    }
    let Some(records) = body["records"].as_array() else {
        return Err(err(400, "records must be an array"));
    };
    let p = db.projects.entry(project.to_string()).or_default();
    let mut accepted = 0;
    for r in records {
        accepted += usize::from(append_record(p, project, r)?);
    }
    Ok(ok(
        json!({"accepted": accepted, "accepted_through": p.audit.last().map(|l| l.seq).unwrap_or(0)}),
    ))
}

fn append_record(p: &mut Project, project: &str, r: &Value) -> Result<bool, Response> {
    if r.as_object()
        .is_some_and(|o| o.keys().any(|k| !AUDIT_FIELDS.contains(&k.as_str())))
    {
        return Err(err(
            422,
            "audit records carry metadata only (seq, timestamp, event, prev_hash, hash)",
        ));
    }
    let seq = r["seq"].as_u64().unwrap_or(0);
    let last = p.audit.last();
    let last_seq = last.map(|l| l.seq).unwrap_or(0);
    if seq <= last_seq {
        return Ok(false);
    }
    let expected_prev = last
        .map(|l| l.hash.clone())
        .unwrap_or_else(|| GENESIS_HASH.into());
    let prev = r["prev_hash"].as_str().unwrap_or_default();
    if seq != last_seq + 1 || prev != expected_prev {
        return Err(Response {
            status: 409,
            body: json!({"error": "audit chain discontinuity", "accepted_through": last_seq}),
        });
    }
    let hash = r["hash"].as_str().unwrap_or_default().to_string();
    let server_prev = last
        .map(|l| l.server_hash.clone())
        .unwrap_or_else(|| GENESIS_HASH.into());
    let server_hash = sha256_hex(format!("{project}|{seq}|{hash}|{server_prev}").as_bytes());
    p.audit.push(IngestedRecord {
        seq,
        timestamp: r["timestamp"].as_str().unwrap_or_default().into(),
        event: r["event"].as_str().unwrap_or_default().into(),
        prev_hash: prev.into(),
        hash,
        server_prev,
        server_hash,
        received_at: now_rfc3339(),
    });
    Ok(true)
}

fn links_to(r: &IngestedRecord, prev: &IngestedRecord, seq: u64, project: &str) -> bool {
    let server_hash =
        sha256_hex(format!("{project}|{}|{}|{}", r.seq, r.hash, prev.server_hash).as_bytes());
    r.seq == seq
        && r.prev_hash == prev.hash
        && r.server_prev == prev.server_hash
        && r.server_hash == server_hash
}

pub fn verify_project_chain(p: &Project, project: &str) -> bool {
    let genesis = IngestedRecord {
        hash: GENESIS_HASH.into(),
        server_hash: GENESIS_HASH.into(),
        ..IngestedRecord::default()
    };
    let previous = std::iter::once(&genesis).chain(&p.audit);
    (1..)
        .zip(p.audit.iter().zip(previous))
        .all(|(seq, (r, prev))| links_to(r, prev, seq, project))
}
