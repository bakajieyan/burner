use crate::http::{err, Request, Response};
use crate::store::Db;
use crate::{admin_log, audit, killswitch, policy, tracker, Config};
use burner_core::crypto::ct_eq;
use serde_json::Value;

pub type Handler = fn(&Config, &mut Db, &Request, &Value) -> (Response, bool);

const ROUTES: &[(&str, &str, Handler)] = &[
    ("GET", "/health", policy::health),
    ("GET", "/v1/bundle", policy::get_bundle),
    ("PUT", "/v1/policy", policy::publish),
    ("POST", "/v1/policy", policy::publish),
    ("POST", "/v1/killswitch", killswitch::set),
    ("POST", "/v1/audit/ingest", audit::ingest),
    ("GET", "/v1/audit/verify", audit::verify),
    ("GET", "/v1/admin/log", admin_log::summary),
    ("POST", "/v1/tracker/sync", tracker::sync),
];

pub fn authorized(token: &Option<String>, req: &Request) -> bool {
    match (token, &req.bearer) {
        (Some(expected), Some(given)) => ct_eq(expected, given),
        _ => false,
    }
}

pub fn auditor_or_admin(cfg: &Config, req: &Request) -> bool {
    authorized(&cfg.admin_token, req) || authorized(&cfg.auditor_token, req)
}

pub fn valid_project(p: &str) -> bool {
    !p.is_empty()
        && p.len() <= 128
        && p.chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
}

fn parse_body(raw: &str) -> Result<Value, Response> {
    if raw.trim().is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_str(raw).map_err(|_| err(400, "body must be JSON"))
}

pub fn route(cfg: &Config, db: &mut Db, req: &Request) -> (Response, bool) {
    let body = match parse_body(&req.body) {
        Ok(body) => body,
        Err(resp) => return (resp, false),
    };
    let Some((_, _, handler)) = ROUTES
        .iter()
        .find(|(method, path, _)| *method == req.method && *path == req.path)
    else {
        return (err(404, "not found"), false);
    };
    handler(cfg, db, req, &body)
}
