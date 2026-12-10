use burner_core::engine::{control_plane_stale, effective_policy};
use burner_core::http;
use burner_core::{BurnerEngine, GateId};
use serde_json::{json, Value};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct Fixture {
    server: Option<Server>,
    url: String,
    data: PathBuf,
    ws: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Fixture {
        let data = temp(&format!("{name}_data"));
        let ws = temp(&format!("{name}_ws"));
        let (server, url) = start(&data);
        Fixture {
            server: Some(server),
            url,
            data,
            ws,
        }
    }

    fn engine(&self, key: &str) -> BurnerEngine {
        let mut e = BurnerEngine::new(self.ws.clone());
        e.control_plane_url = Some(self.url.clone());
        e.pinned_key = Some(key.into());
        e.project = "proj".into();
        e
    }

    fn initialized_engine(&self) -> BurnerEngine {
        let e = self.engine("org-key");
        e.init("chg-cp".into(), "Control plane".into(), vec![])
            .unwrap();
        e
    }

    fn admin(&self, method: &str, path: &str, body: Value) -> Value {
        let r = http::request(
            method,
            &format!("{}{path}", self.url),
            Some("admin-token"),
            Some(&body.to_string()),
        )
        .unwrap();
        assert_eq!(r.status, 200, "{path}: {}", r.body);
        serde_json::from_str(&r.body).unwrap()
    }

    fn publish_team_policy(&self) {
        self.admin(
            "PUT",
            "/v1/policy",
            json!({"project": "proj", "layer": {"min_review_depth": 2, "require_all_gates": false}}),
        );
    }

    fn freeze(&self) {
        self.admin(
            "POST",
            "/v1/killswitch",
            json!({"id": "ks-freeze", "scope": "org", "reason": "incident"}),
        );
    }

    fn frozen_engine(&self) -> BurnerEngine {
        self.publish_team_policy();
        let e = self.initialized_engine();
        e.sync_control_plane().unwrap();
        self.freeze();
        e.sync_control_plane().unwrap();
        e
    }

    fn stop(&mut self) {
        self.server.take();
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        self.stop();
        let _ = std::fs::remove_dir_all(&self.data);
        let _ = std::fs::remove_dir_all(&self.ws);
    }
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("burner_cp_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn healthy_after_wait(url: &str) -> bool {
    if http::request("GET", &format!("{url}/health"), None, None).is_ok_and(|r| r.status == 200) {
        return true;
    }
    sleep(Duration::from_millis(50));
    false
}

fn start(data: &std::path::Path) -> (Server, String) {
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let addr = format!("127.0.0.1:{port}");
    let server = Server(
        Command::new(env!("CARGO_BIN_EXE_burner-control-plane"))
            .env("BURNER_CP_ADDR", &addr)
            .env("BURNER_CP_DATA_DIR", data)
            .env("BURNER_CP_SIGNING_KEY", "org-key")
            .env("BURNER_CP_ADMIN_TOKEN", "admin-token")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let url = format!("http://{addr}");
    let ready = (0..100).any(|_| healthy_after_wait(&url));
    assert!(ready, "control plane did not start");
    (server, url)
}

#[test]
fn policy_publish_requires_admin_token() {
    let fx = Fixture::new("auth");
    let denied = http::request(
        "PUT",
        &format!("{}/v1/policy", fx.url),
        None,
        Some(r#"{"project":"proj","layer":{}}"#),
    )
    .unwrap();
    assert_eq!(denied.status, 403);
    fx.publish_team_policy();
}

#[test]
fn signed_team_policy_applies_without_relaxing_mandatory_settings() {
    let fx = Fixture::new("signed");
    fx.publish_team_policy();
    let e = fx.initialized_engine();
    let sync = e.sync_control_plane().unwrap();
    assert_eq!(sync.mode, "reachable");
    assert!(sync.signature_verified);
    assert!(sync.audit_flushed >= 1);
    let policy = e.effective_policy().unwrap();
    assert_eq!(policy.min_review_depth, 2);
    assert!(
        policy.require_all_gates,
        "mandatory settings are never relaxable"
    );
    assert!(policy.sources["min_review_depth"].starts_with("team"));
}

#[test]
fn bundle_signed_with_another_key_is_rejected() {
    let fx = Fixture::new("wrongkey");
    fx.publish_team_policy();
    fx.initialized_engine().sync_control_plane().unwrap();
    let bad = fx.engine("attacker-key").sync_control_plane().unwrap();
    assert!(bad.error.unwrap_or_default().contains("signature"));
}

#[test]
fn org_kill_switch_blocks_gate() {
    let fx = Fixture::new("killswitch");
    fx.publish_team_policy();
    let e = fx.initialized_engine();
    e.sync_control_plane().unwrap();
    fx.freeze();
    let sync = e.sync_control_plane().unwrap();
    assert_eq!(sync.kill_switches_active, 1);
    let state = e.state().unwrap();
    let eval = e.compute_gate(&state, GateId::G9);
    assert!(
        eval.reasons.iter().any(|r| r.contains("ks-freeze")),
        "{:?}",
        eval.reasons
    );
}

#[test]
fn ingested_audit_chain_verifies() {
    let fx = Fixture::new("audit");
    fx.frozen_engine();
    let verify = http::request(
        "GET",
        &format!("{}/v1/audit/verify?project=proj", fx.url),
        Some("admin-token"),
        None,
    )
    .unwrap();
    let verify: Value = serde_json::from_str(&verify.body).unwrap();
    assert_eq!(verify["valid"], true);
    assert!(verify["records"].as_u64().unwrap() >= 2);
}

#[test]
fn offline_sync_keeps_cached_kill_switch() {
    let mut fx = Fixture::new("offline");
    let e = fx.frozen_engine();
    fx.stop();
    let offline = e.sync_control_plane().unwrap();
    assert_eq!(offline.mode, "unreachable_cache_valid");
    assert_eq!(
        offline.kill_switches_active, 1,
        "cached kill switch stays in effect"
    );
}

#[test]
fn expired_cache_falls_back_to_baseline_but_honors_kill_switch() {
    let mut fx = Fixture::new("stale");
    let e = fx.frozen_engine();
    fx.stop();
    e.sync_control_plane().unwrap();
    let mut state = e.state().unwrap();
    state.control_plane.fetched_at = Some("2000-01-01T00:00:00Z".into());
    e.storage.save_state(&state).unwrap();
    let state = e.state().unwrap();
    assert!(control_plane_stale(&state));
    let policy = effective_policy(&state);
    assert!(policy.control_plane_stale);
    assert_eq!(
        policy.min_review_depth, 1,
        "expired cache falls back to the repository baseline"
    );
    let eval = e.compute_gate(&state, GateId::G9);
    assert!(
        eval.reasons.iter().any(|r| r.contains("ks-freeze")),
        "cached kill switch honored regardless of age"
    );
    assert!(eval.notes.iter().any(|n| n.contains("control-plane-stale")));
}

#[test]
fn slow_idle_client_does_not_block_health_checks() {
    let fx = Fixture::new("concurrent");
    let addr = fx.url.trim_start_matches("http://");
    let _idle = std::net::TcpStream::connect(addr).unwrap();
    let started = std::time::Instant::now();
    let r = http::request("GET", &format!("{}/health", fx.url), None, None).unwrap();
    assert_eq!(r.status, 200);
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "idle client blocked /health for {:?}",
        started.elapsed()
    );
}
