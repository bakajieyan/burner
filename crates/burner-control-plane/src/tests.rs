use crate::audit::verify_project_chain;
use crate::http::Request;
use crate::routes::route;
use crate::store::Db;
use crate::Config;
use burner_core::audit::GENESIS_HASH;
use burner_core::crypto::{hmac_sha256_hex, sha256_hex};
use serde_json::{json, Value};

fn cfg() -> Config {
    Config {
        data_dir: std::env::temp_dir(),
        signing_key: Some("k".into()),
        admin_token: Some("admin".into()),
        auditor_token: None,
    }
}

fn req(method: &str, path: &str, bearer: Option<&str>, body: Value) -> Request {
    let (p, q) = path.split_once('?').unwrap_or((path, ""));
    Request {
        method: method.into(),
        path: p.into(),
        query: q
            .split('&')
            .filter_map(|kv| kv.split_once('='))
            .map(|(k, v)| (k.into(), v.into()))
            .collect(),
        bearer: bearer.map(str::to_string),
        body: if body.is_null() {
            String::new()
        } else {
            body.to_string()
        },
    }
}

#[test]
fn signed_bundle_and_admin_auth() {
    let cfg = cfg();
    let mut db = Db::default();
    let denied = route(
        &cfg,
        &mut db,
        &req(
            "PUT",
            "/v1/policy",
            None,
            json!({"project": "p", "layer": {}}),
        ),
    )
    .0;
    assert_eq!(denied.status, 403);
    let set = route(
        &cfg,
        &mut db,
        &req(
            "PUT",
            "/v1/policy",
            Some("admin"),
            json!({"project": "p", "layer": {"min_review_depth": 2}}),
        ),
    )
    .0;
    assert_eq!(set.status, 200);
    let b = route(
        &cfg,
        &mut db,
        &req("GET", "/v1/bundle?project=p", None, Value::Null),
    )
    .0
    .body;
    let digest = b["digest"].as_str().unwrap();
    assert_eq!(
        sha256_hex(b["payload"].as_str().unwrap().as_bytes()),
        digest
    );
    assert_eq!(
        b["signature"].as_str().unwrap(),
        hmac_sha256_hex(b"k", digest.as_bytes())
    );
    assert_eq!(db.admin_log.len(), 1);
}

#[test]
fn audit_ingest_is_chained_idempotent_and_minimal() {
    let cfg = cfg();
    let mut db = Db::default();
    let r1 =
        json!({"seq": 1, "timestamp": "t", "event": "e", "prev_hash": GENESIS_HASH, "hash": "h1"});
    let r2 = json!({"seq": 2, "timestamp": "t", "event": "e", "prev_hash": "h1", "hash": "h2"});
    let body = json!({"project": "p", "records": [r1.clone(), r2]});
    assert_eq!(
        route(
            &cfg,
            &mut db,
            &req("POST", "/v1/audit/ingest", None, body.clone())
        )
        .0
        .body["accepted"],
        2
    );
    assert_eq!(
        route(&cfg, &mut db, &req("POST", "/v1/audit/ingest", None, body))
            .0
            .body["accepted"],
        0
    );
    let gap = json!({"project": "p", "records": [{"seq": 4, "timestamp": "t", "event": "e", "prev_hash": "x", "hash": "h4"}]});
    assert_eq!(
        route(&cfg, &mut db, &req("POST", "/v1/audit/ingest", None, gap))
            .0
            .status,
        409
    );
    let leaky = json!({"project": "p", "records": [{"seq": 3, "summary": "secret", "prev_hash": "h2", "hash": "h3"}]});
    assert_eq!(
        route(&cfg, &mut db, &req("POST", "/v1/audit/ingest", None, leaky))
            .0
            .status,
        422
    );
    assert!(verify_project_chain(&db.projects["p"], "p"));
    db.projects.get_mut("p").unwrap().audit[0].hash = "tampered".into();
    assert!(!verify_project_chain(&db.projects["p"], "p"));
}

#[test]
fn connector_kill_switch_blocks_tracker_relay() {
    let cfg = cfg();
    let mut db = Db::default();
    let item = json!({"project": "p", "item": {"idempotency_key": "a+1", "tracker": "linear"}});
    assert_eq!(
        route(
            &cfg,
            &mut db,
            &req("POST", "/v1/tracker/sync", None, item.clone())
        )
        .0
        .body["status"],
        "queued"
    );
    assert_eq!(
        route(
            &cfg,
            &mut db,
            &req("POST", "/v1/tracker/sync", None, item.clone())
        )
        .0
        .body["status"],
        "duplicate"
    );
    route(
        &cfg,
        &mut db,
        &req(
            "POST",
            "/v1/killswitch",
            Some("admin"),
            json!({"id": "ks1", "scope": "connector", "target": "linear", "reason": "r"}),
        ),
    );
    let other = json!({"project": "p", "item": {"idempotency_key": "b+1", "tracker": "linear"}});
    assert_eq!(
        route(&cfg, &mut db, &req("POST", "/v1/tracker/sync", None, other))
            .0
            .status,
        423
    );
}
