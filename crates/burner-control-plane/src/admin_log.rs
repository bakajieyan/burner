use crate::http::{err, ok, Request, Response};
use crate::routes::auditor_or_admin;
use crate::store::Db;
use crate::Config;
use serde_json::{json, Value};

pub fn summary(cfg: &Config, db: &mut Db, req: &Request, _body: &Value) -> (Response, bool) {
    if !auditor_or_admin(cfg, req) {
        return (err(403, "auditor or admin token required"), false);
    }
    (
        ok(
            json!({"entries": db.admin_log.len(), "tip": db.admin_log.last().map(|e| e.hash.clone())}),
        ),
        false,
    )
}
