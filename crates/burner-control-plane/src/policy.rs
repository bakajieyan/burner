use crate::http::{err, ok, Request, Response};
use crate::routes::{authorized, valid_project};
use crate::store::Db;
use crate::Config;
use burner_core::crypto::{hmac_sha256_hex, sha256_hex};
use burner_core::time::now_rfc3339;
use serde_json::{json, Value};

pub fn health(cfg: &Config, _db: &mut Db, _req: &Request, _body: &Value) -> (Response, bool) {
    (
        ok(json!({"status": "ok", "signed": cfg.signing_key.is_some()})),
        false,
    )
}

pub fn get_bundle(cfg: &Config, db: &mut Db, req: &Request, _body: &Value) -> (Response, bool) {
    let project = req.query.get("project").cloned().unwrap_or_default();
    if !valid_project(&project) {
        return (err(400, "invalid project"), false);
    }
    (ok(bundle(cfg, db, &project)), false)
}

pub fn publish(cfg: &Config, db: &mut Db, req: &Request, body: &Value) -> (Response, bool) {
    if !authorized(&cfg.admin_token, req) {
        return (err(403, "team admin token required"), false);
    }
    let project = body["project"].as_str().unwrap_or_default().to_string();
    if !valid_project(&project) || !body["layer"].is_object() {
        return (err(400, "project and layer object required"), false);
    }
    let mut layer = body["layer"].clone();
    layer["kind"] = json!("team");
    let p = db.projects.entry(project.clone()).or_default();
    p.policy_version += 1;
    layer["version"] = json!(format!("team-{}", p.policy_version));
    p.team_layer = Some(layer);
    let version = p.policy_version;
    db.admin("policy_publish", format!("{project} v{version}"));
    (ok(json!({"project": project, "version": version})), true)
}

fn bundle(cfg: &Config, db: &Db, project: &str) -> Value {
    let p = db.projects.get(project).cloned().unwrap_or_default();
    let kill_switches: Vec<&Value> = db
        .kill_switches
        .values()
        .filter(|k| k["active"] == json!(true))
        .collect();
    let payload = json!({
        "project": project,
        "version": p.policy_version,
        "issued_at": now_rfc3339(),
        "team_layer": p.team_layer,
        "kill_switches": kill_switches,
    })
    .to_string();
    let digest = sha256_hex(payload.as_bytes());
    let signature = cfg
        .signing_key
        .as_ref()
        .map(|k| hmac_sha256_hex(k.as_bytes(), digest.as_bytes()));
    json!({"version": p.policy_version, "payload": payload, "digest": digest, "signature": signature})
}
