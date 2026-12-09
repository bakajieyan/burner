mod common;

use common::{workspace, Client};
use serde_json::{json, Value};
use std::fs;

#[test]
fn tools_list_annotations_and_structured_content() {
    let root = workspace("protocol");
    let mut c = Client::start(&root);
    let list = c.rpc("tools/list", json!({}));
    let tools = list["result"]["tools"].as_array().unwrap();
    assert!(!tools.is_empty());
    for tool in tools {
        assert_annotations_present(tool);
    }
    assert_tool_hints(tools, "burner_next", true, false);
    assert_tool_hints(tools, "burner_blob_get", true, false);
    assert_tool_hints(tools, "burner_control_plane_sync", false, true);
    assert_idempotent(tools, "burner_docs_scaffold", true);
    assert_idempotent(tools, "burner_assumption_record", false);
    assert_structured_content(&mut c);
    let _ = fs::remove_dir_all(&root);
}

fn assert_annotations_present(tool: &Value) {
    let name = tool["name"].as_str().unwrap_or("<unnamed>");
    let ann = tool
        .get("annotations")
        .unwrap_or_else(|| panic!("{name}: missing annotations"));
    for key in [
        "readOnlyHint",
        "destructiveHint",
        "idempotentHint",
        "openWorldHint",
    ] {
        assert!(ann[key].is_boolean(), "{name}: {key} is not boolean");
    }
    assert_eq!(ann["destructiveHint"], false, "{name}: destructiveHint");
}

fn assert_tool_hints(tools: &[Value], name: &str, read_only: bool, open_world: bool) {
    let tool = tools
        .iter()
        .find(|t| t["name"] == name)
        .unwrap_or_else(|| panic!("tool {name} not found"));
    assert_eq!(tool["annotations"]["readOnlyHint"], read_only, "{name}");
    assert_eq!(tool["annotations"]["openWorldHint"], open_world, "{name}");
}

fn assert_idempotent(tools: &[Value], name: &str, expected: bool) {
    let tool = tools
        .iter()
        .find(|t| t["name"] == name)
        .unwrap_or_else(|| panic!("tool {name} not found"));
    assert_eq!(tool["annotations"]["idempotentHint"], expected, "{name}");
}

fn assert_structured_content(c: &mut Client) {
    let ok = c.rpc(
        "tools/call",
        json!({"name": "burner_next", "arguments": {}}),
    );
    let res = &ok["result"];
    assert_eq!(res["isError"], false);
    let text: Value = serde_json::from_str(res["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(res["structuredContent"], text);

    let err = c.rpc(
        "tools/call",
        json!({"name": "burner_release_set", "arguments": {"version": "not-semver"}}),
    );
    let eres = &err["result"];
    assert_eq!(eres["isError"], true);
    assert!(eres.get("structuredContent").is_none());
}

#[test]
fn intensive_parallel_mcp_calls_preserve_all_updates() {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};

    let root = workspace("parallel_mcp");
    let mut child = Command::new(env!("CARGO_BIN_EXE_burner-mcp"))
        .env("BURNER_WORKSPACE", &root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn burner-mcp");
    let mut stdin = child.stdin.take().unwrap();
    send_parallel_burst(&mut stdin, 20);
    drop(stdin);

    let reader = BufReader::new(child.stdout.take().unwrap());
    let responses: Vec<Value> = reader
        .lines()
        .map(|l| serde_json::from_str(&l.unwrap()).unwrap())
        .collect();
    let _ = child.wait();
    assert_eq!(responses.len(), 40);
    for resp in &responses {
        assert_eq!(resp["result"]["isError"], false, "failed response: {resp}");
    }
    let mut c = Client::start(&root);
    let (is_error, state) = c.call("burner_state_get", json!({"section": "assumptions"}));
    assert!(!is_error, "state_get failed: {state}");
    assert_eq!(state["total"], 21, "auto-init + 20 assumptions: {state}");
    let _ = fs::remove_dir_all(&root);
}

fn send_parallel_burst(stdin: &mut impl std::io::Write, pairs: usize) {
    for i in 0..pairs {
        let write_req = json!({
            "jsonrpc": "2.0", "id": i * 2 + 1, "method": "tools/call",
            "params": {"name": "burner_assumption_record", "arguments": {"text": format!("parallel assumption {i}")}}
        });
        let read_req = json!({
            "jsonrpc": "2.0", "id": i * 2 + 2, "method": "tools/call",
            "params": {"name": "burner_next", "arguments": {}}
        });
        writeln!(stdin, "{write_req}").unwrap();
        writeln!(stdin, "{read_req}").unwrap();
    }
    stdin.flush().unwrap();
}

#[test]
fn stop_hook_babysits_active_change_and_respects_holds() {
    let root = workspace("stop_hook");
    assert_eq!(run_stop_hook(&root, "{}"), json!({}));

    let mut c = Client::start(&root);
    let _ = c.call("burner_next", json!({}));
    assert_eq!(
        run_stop_hook(&root, r#"{"status":"completed","loop_count":0}"#),
        json!({"followup_message": "/burner next"})
    );
    assert_eq!(
        run_stop_hook(&root, r#"{"status":"aborted","loop_count":0}"#),
        json!({})
    );
    assert_eq!(
        run_stop_hook(&root, r#"{"status":"completed","loop_count":20}"#),
        json!({})
    );

    let _ = c.call(
        "burner_approval_stage",
        json!({
            "category": "external_publication",
            "action": "push branch",
            "resource": "origin",
            "environment": "production",
            "risk": "low",
            "impact": "public",
            "alternatives": "none",
            "reversibility": "revert"
        }),
    );
    assert_eq!(
        run_stop_hook(&root, r#"{"status":"completed","loop_count":0}"#),
        json!({"followup_message": "/burner next"})
    );
    let _ = fs::remove_dir_all(&root);
}

fn run_stop_hook(root: &std::path::Path, stdin_body: &str) -> Value {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let mut child = Command::new(env!("CARGO_BIN_EXE_burner-mcp"))
        .args(["hook", "stop"])
        .env("BURNER_WORKSPACE", root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn burner-mcp hook stop");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin_body.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "hook stop failed");
    serde_json::from_slice(&out.stdout).unwrap()
}
