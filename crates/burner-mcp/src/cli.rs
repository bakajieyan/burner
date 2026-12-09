use crate::SERVER_NAME;
use burner_core::conventions::{is_conventional_branch, is_conventional_commit};
use burner_core::engine::active_kill_switches;
use burner_core::BurnerEngine;
use serde_json::{json, Value};
use std::io::Read;

/// Human and CI operations. Agents must never run approval or execution: a conversational
/// yes is not an approval.
pub fn run(engine: &BurnerEngine, args: &[String]) -> i32 {
    let result = match args[0].as_str() {
        "--version" | "version" => Ok(format!("{SERVER_NAME} {}", env!("CARGO_PKG_VERSION"))),
        "approval" => approval(engine, args),
        "execution" => execution(engine, args),
        "lint" => lint(args),
        "hook" => hook(engine, args),
        _ => Err("usage: burner-mcp [--version | approval ... | execution ... | lint ... | hook stop]; with no arguments it serves MCP over stdio".into()),
    };
    match result {
        Ok(msg) => {
            println!("{msg}");
            0
        }
        Err(err) => {
            eprintln!("error: {err}");
            1
        }
    }
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn approval(engine: &BurnerEngine, args: &[String]) -> Result<String, String> {
    match (args.get(1), flag(args, "--approver")) {
        (Some(id), Some(approver)) if args.iter().any(|a| a == "--approve" || a == "--reject") => {
            engine
                .decide_approval(id, &approver, args.iter().any(|a| a == "--approve"))
                .map(|d| format!("{id}: {d:?}"))
        }
        _ => Err("usage: burner-mcp approval <id> --approve|--reject --approver <name>".into()),
    }
}

fn execution(engine: &BurnerEngine, args: &[String]) -> Result<String, String> {
    match (args.get(1), flag(args, "--result")) {
        (Some(id), Some(result)) => engine
            .record_execution_result(id, &result)
            .map(|_| format!("{id}: execution recorded")),
        _ => Err("usage: burner-mcp execution <id> --result <text>".into()),
    }
}

/// Checks a commit header and/or a branch name; fails on the first nonconforming one.
fn lint(args: &[String]) -> Result<String, String> {
    let (commit, branch) = (flag(args, "--commit"), flag(args, "--branch"));
    if commit.is_none() && branch.is_none() {
        return Err("usage: burner-mcp lint [--commit <header>] [--branch <name>]".into());
    }
    if let Some(c) = commit.as_deref().filter(|c| !is_conventional_commit(c)) {
        return Err(format!("not a Conventional Commits header: {c}"));
    }
    if let Some(b) = branch.as_deref().filter(|b| !is_conventional_branch(b)) {
        return Err(format!("not a Conventional Branch name: {b}"));
    }
    Ok("conventions: ok".into())
}

fn hook(engine: &BurnerEngine, args: &[String]) -> Result<String, String> {
    if args.get(1).map(String::as_str) != Some("stop") {
        return Err("usage: burner-mcp hook stop".into());
    }
    Ok(hook_stop(engine).to_string())
}

fn read_hook_input() -> Value {
    let mut raw = String::new();
    let _ = std::io::stdin().read_to_string(&mut raw);
    serde_json::from_str(&raw).unwrap_or(Value::Null)
}

fn hook_stop(engine: &BurnerEngine) -> Value {
    if !engine.storage.state_exists() {
        return json!({});
    }
    let input = read_hook_input();
    let status = input["status"].as_str().unwrap_or("completed");
    let loops = input["loop_count"].as_u64().unwrap_or(0);
    if status != "completed" || loops >= 5 {
        return json!({});
    }
    let Ok(state) = engine.state() else {
        return json!({});
    };
    if state.completed || !active_kill_switches(&state).is_empty() {
        return json!({});
    }
    let Ok(next) = engine.next() else {
        return json!({});
    };
    if next.staged_approvals > 0 && !next.ready_to_advance {
        return json!({});
    }
    json!({"followup_message": "/burner next"})
}
