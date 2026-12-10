#![allow(dead_code)]

use burner_core::crypto::sha256_hex;
use burner_core::docs::{REQUIRED_COLLECTIONS, REQUIRED_DOCS};
use burner_core::environments::POLICIES;
use burner_core::{GateId, Phase};
use serde_json::{json, Value};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

const SUMMARY_CHARS: usize = 2_000 * 4;
const HARD_CAP_CHARS: usize = 8_000 * 4;

pub struct Client {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
    pub max_summary_chars: usize,
}

impl Client {
    pub fn start(workspace: &Path) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_burner-mcp"))
            .env("BURNER_WORKSPACE", workspace)
            .env_remove("BURNER_CONTROL_PLANE_URL")
            .current_dir(workspace)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn burner-mcp");
        let stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        let mut c = Client {
            child,
            stdin,
            stdout,
            next_id: 0,
            max_summary_chars: 0,
        };
        let init = c.rpc("initialize", json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "test", "version": "0"}}));
        assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
        writeln!(
            c.stdin,
            "{}",
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"})
        )
        .unwrap();
        c
    }

    pub fn rpc(&mut self, method: &str, params: Value) -> Value {
        self.next_id += 1;
        let msg = json!({"jsonrpc": "2.0", "id": self.next_id, "method": method, "params": params});
        writeln!(self.stdin, "{msg}").unwrap();
        self.stdin.flush().unwrap();
        let mut line = String::new();
        self.stdout.read_line(&mut line).unwrap();
        let resp: Value =
            serde_json::from_str(&line).unwrap_or_else(|e| panic!("bad response {line}: {e}"));
        assert_eq!(resp["id"], self.next_id);
        resp
    }

    /// Calls a tool and returns `(is_error, payload)`, enforcing the response budgets.
    pub fn call(&mut self, name: &str, args: Value) -> (bool, Value) {
        let full = args["detail"] == "full" || name == "burner_blob_get";
        let resp = self.rpc("tools/call", json!({"name": name, "arguments": args}));
        let result = &resp["result"];
        let text = result["content"][0]["text"]
            .as_str()
            .unwrap_or_else(|| panic!("{name}: no text in {resp}"));
        assert!(text.len() <= HARD_CAP_CHARS, "{name} exceeded the hard cap");
        if !full {
            assert!(
                text.len() <= SUMMARY_CHARS,
                "{name} exceeded the summary budget: {} chars",
                text.len()
            );
            self.max_summary_chars = self.max_summary_chars.max(text.len());
        }
        (
            result["isError"] == true,
            serde_json::from_str(text).unwrap(),
        )
    }

    pub fn ok(&mut self, name: &str, args: Value) -> Value {
        let (err, v) = self.call(name, args.clone());
        assert!(!err, "{name} {args} failed: {v}");
        v
    }

    pub fn fails(&mut self, name: &str, args: Value) -> String {
        let (err, v) = self.call(name, args.clone());
        assert!(err, "{name} {args} unexpectedly succeeded: {v}");
        v["error"].as_str().unwrap_or_default().to_string()
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub fn workspace(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("burner_it_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

pub fn write(root: &Path, rel: &str, body: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, body).unwrap();
}

pub fn fill_docs(root: &Path) {
    let mut all: Vec<String> = REQUIRED_DOCS.iter().map(|s| s.to_string()).collect();
    all.push(format!("{}/adr-0001-example.md", REQUIRED_COLLECTIONS[0].0));
    all.push(format!(
        "{}/runbook-0001-example.md",
        REQUIRED_COLLECTIONS[1].0
    ));
    for rel in all {
        write(
            root,
            &rel,
            "# Document\n\nLifecycle status: current implementation\n\nOwner: platform team\n",
        );
    }
}

/// Satisfies every gate a phase requires, then advances to the next phase.
pub fn satisfy_phase_and_advance(c: &mut Client, root: &Path, phase: Phase) {
    for &g in phase.required_gates() {
        satisfy_gate(c, root, g);
    }
    c.ok("burner_phase_transition", json!({}));
}

/// Produces and registers every register artifact and check a gate needs.
pub fn satisfy_gate(c: &mut Client, root: &Path, gate: GateId) {
    let first_artifact = register_gate_artifacts(c, root, gate);
    record_promotion(c, root, gate);
    if gate.requires_executed_check() {
        c.ok(
            "burner_check_record",
            json!({"gate": gate.as_str(), "name": format!("{}-suite", gate.as_str()), "state": "passed", "command": "cargo test --workspace", "summary": "all green"}),
        );
    }
    if gate.requires_completeness_ledger() {
        c.ok(
            "burner_completeness_assess",
            json!({"item": format!("{} scope", gate.as_str()), "dimension": "scope", "status": "covered", "evidence_ids": [first_artifact], "reviewer": "burner-reviewer"}),
        );
    }
    match gate {
        GateId::G4 => {
            c.ok("burner_evidence_record", json!({"gate": "G4", "kind": "review", "summary": "independent review passed", "artifact_ids": [first_artifact]}));
        }
        GateId::G12 => {
            c.ok("burner_release_set", json!({"version": "1.0.0"}));
        }
        GateId::G14 => stage_production_approval(c, root, &first_artifact),
        _ => {}
    }
}

/// Records the environment a promotion gate deploys the G8 immutable artifact into.
fn record_promotion(c: &mut Client, root: &Path, gate: GateId) {
    let (environment, data, deployment) = match gate {
        GateId::G9 => ("development", "synthetic", "automated"),
        GateId::G10 => ("integration", "synthetic", "automated"),
        GateId::G11 => ("staging", "anonymized", "automated"),
        GateId::G13 => ("canary", "production", "controlled"),
        GateId::G14 => ("production", "production", "approved-automated"),
        _ => return,
    };
    c.ok(
        "burner_practice_record",
        environment_record(root, environment, data, deployment),
    );
}

fn active_slug(root: &Path) -> String {
    let state: Value =
        serde_json::from_str(&fs::read_to_string(root.join(".burner/state.json")).unwrap())
            .unwrap();
    state["change_id"].as_str().unwrap().to_string()
}

pub fn environment_record(root: &Path, environment: &str, data: &str, deployment: &str) -> Value {
    let slug = active_slug(root);
    let artifact = fs::read(root.join(format!("{slug}/G8/immutable-artifact.md"))).unwrap();
    let policies: serde_json::Map<String, Value> = POLICIES
        .iter()
        .map(|p| (p.to_string(), json!(true)))
        .collect();
    json!({"practice": "environment", "kind": "promotion", "summary": format!("deployed to {environment}"),
           "payload": {"environment": environment, "artifact_digest": sha256_hex(&artifact), "data": data,
                       "deployment": deployment, "policies": policies, "drift": "none"}})
}

/// Registers the gate's required artifacts and returns the first artifact id (empty if none).
fn register_gate_artifacts(c: &mut Client, root: &Path, gate: GateId) -> String {
    let mut ids: Vec<String> = Vec::new();
    for kind in gate.required_artifact_kinds() {
        ids.push(register_gate_artifact(c, root, gate, kind));
    }
    ids.into_iter().next().unwrap_or_default()
}

fn register_gate_artifact(c: &mut Client, root: &Path, gate: GateId, kind: &str) -> String {
    let slug = active_slug(root);
    let rel = format!("{slug}/{}/{kind}.md", gate.as_str());
    let body = if kind == "changelog" {
        "# Changelog\n\nLifecycle status: current implementation\n\n## 1.0.0\n- feat: initial release\n".to_string()
    } else {
        format!("# {kind}\n\nLifecycle status: current implementation\n")
    };
    write(root, &rel, &body);
    let a = c.ok(
        "burner_artifact_register",
        json!({"path": rel, "kind": kind}),
    );
    assert_eq!(a["status"], "registered");
    assert_eq!(a["gate"], gate.as_str());
    a["id"].as_str().unwrap().to_string()
}

fn stage_production_approval(c: &mut Client, root: &Path, first_artifact: &str) {
    let a = c.ok(
        "burner_approval_stage",
        json!({
            "category": "production_deployment", "action": "deploy 1.0.0 to production", "resource": "web",
            "environment": "production", "risk": "medium", "impact": "all users", "alternatives": "delay",
            "reversibility": "rollback to previous artifact", "evidence": [first_artifact]
        }),
    );
    assert_eq!(a["status"], "approved");
    let manifest: Value = serde_json::from_str(
        &fs::read_to_string(root.join(a["manifest"].as_str().unwrap())).unwrap(),
    )
    .unwrap();
    for field in [
        "requester",
        "approver",
        "action",
        "resource",
        "environment",
        "risk",
        "impact",
        "alternatives",
        "reversibility",
        "evidence",
        "decision",
        "timestamp",
        "expiry",
        "execution_result",
        "revision",
    ] {
        assert!(manifest.get(field).is_some(), "manifest missing {field}");
    }
    assert_eq!(manifest["status"], "approved");
}
