use crate::http::{err, ok, Request, Response};
use crate::routes::authorized;
use crate::store::Db;
use crate::Config;
use burner_core::time::now_rfc3339;
use serde_json::{json, Value};

const SCOPES: &[&str] = &["org", "release", "feature", "connector"];

pub fn set(cfg: &Config, db: &mut Db, req: &Request, body: &Value) -> (Response, bool) {
    if !authorized(&cfg.admin_token, req) {
        return (err(403, "team admin token required"), false);
    }
    let id = body["id"].as_str().unwrap_or_default().to_string();
    let scope = body["scope"].as_str().unwrap_or_default();
    if id.is_empty() || !SCOPES.contains(&scope) {
        return (
            err(
                400,
                "id and scope (org, release, feature, connector) required",
            ),
            false,
        );
    }
    let record = json!({
        "id": id,
        "scope": scope,
        "target": body["target"],
        "active": body["active"].as_bool().unwrap_or(true),
        "reason": body["reason"].as_str().unwrap_or_default(),
        "set_by": body["set_by"].as_str().unwrap_or("team-admin"),
        "set_at": now_rfc3339(),
    });
    db.kill_switches.insert(id.clone(), record.clone());
    db.admin(
        "killswitch_set",
        format!("{id} {scope} active={}", record["active"]),
    );
    (ok(record), true)
}
