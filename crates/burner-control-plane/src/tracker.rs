use crate::http::{err, ok, Request, Response};
use crate::store::Db;
use crate::Config;
use serde_json::{json, Value};

fn connector_blocked(db: &Db, tracker: &str) -> bool {
    db.kill_switches.values().any(|k| {
        k["active"] == json!(true)
            && k["scope"] == json!("connector")
            && (k["target"].is_null() || k["target"] == json!(tracker))
    })
}

pub fn sync(_cfg: &Config, db: &mut Db, _req: &Request, body: &Value) -> (Response, bool) {
    let key = body["item"]["idempotency_key"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    if key.is_empty() {
        return (err(400, "item.idempotency_key required"), false);
    }
    let tracker = body["item"]["tracker"].as_str().unwrap_or_default();
    if connector_blocked(db, tracker) {
        return (err(423, "connector kill switch active"), false);
    }
    if db.tracker_items.contains_key(&key) {
        return (ok(json!({"status": "duplicate", "key": key})), false);
    }
    db.tracker_items.insert(key.clone(), body["item"].clone());
    (ok(json!({"status": "queued", "key": key})), true)
}
