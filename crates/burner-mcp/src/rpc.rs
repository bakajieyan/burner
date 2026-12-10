use crate::definitions::tool_definitions;
use crate::dispatch::call_tool;
use crate::shaping::shape;
use crate::SERVER_NAME;
use burner_core::BurnerEngine;
use serde_json::{json, Map, Value};
use std::io::{self, BufRead, Write};
use std::sync::{mpsc, Mutex};
use std::thread;

const SUPPORTED_PROTOCOLS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];

fn worker_count() -> usize {
    thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(4)
        .clamp(2, 16)
}

pub fn serve(engine: &BurnerEngine) {
    let (tx, rx) = mpsc::channel::<String>();
    let rx = Mutex::new(rx);
    let stdout = Mutex::new(io::stdout());
    thread::scope(|scope| {
        for _ in 0..worker_count() {
            scope.spawn(|| worker_loop(engine, &rx, &stdout));
        }
        for line in io::stdin().lock().lines().map_while(Result::ok) {
            let _ = tx.send(line);
        }
        drop(tx);
    });
}

fn recv_line(rx: &Mutex<mpsc::Receiver<String>>) -> Option<String> {
    rx.lock().ok()?.recv().ok()
}

fn handle_line(engine: &BurnerEngine, line: &str, stdout: &Mutex<io::Stdout>) {
    let Some(resp) = respond(engine, line) else {
        return;
    };
    let _ = write_line(stdout, &resp);
}

fn worker_loop(
    engine: &BurnerEngine,
    rx: &Mutex<mpsc::Receiver<String>>,
    stdout: &Mutex<io::Stdout>,
) {
    while let Some(line) = recv_line(rx) {
        handle_line(engine, &line, stdout);
    }
}

fn write_line(stdout: &Mutex<io::Stdout>, resp: &Value) -> io::Result<()> {
    let mut line = resp.to_string();
    line.push('\n');
    let mut out = stdout.lock().unwrap_or_else(|p| p.into_inner());
    out.write_all(line.as_bytes())?;
    out.flush()
}

fn respond(engine: &BurnerEngine, line: &str) -> Option<Value> {
    if line.trim().is_empty() {
        return None;
    }
    match serde_json::from_str::<Value>(line) {
        Ok(Value::Array(batch)) => {
            let out: Vec<Value> = batch
                .into_iter()
                .filter_map(|m| handle(engine, m))
                .collect();
            (!out.is_empty()).then_some(Value::Array(out))
        }
        Ok(msg) => handle(engine, msg),
        Err(err) => Some(rpc_error(
            Value::Null,
            -32700,
            &format!("parse error: {err}"),
        )),
    }
}

fn rpc_error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

pub fn handle(engine: &BurnerEngine, msg: Value) -> Option<Value> {
    let id = msg.get("id").cloned()?;
    let method = msg
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    let result = match method {
        "initialize" => initialize(&params),
        "ping" => json!({}),
        "tools/list" => json!({"tools": tool_definitions()}),
        "tools/call" => call(engine, &params),
        "resources/list" => json!({"resources": []}),
        "prompts/list" => json!({"prompts": []}),
        _ => {
            return Some(rpc_error(
                id,
                -32601,
                &format!("method not found: {method}"),
            ))
        }
    };
    Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

fn initialize(params: &Value) -> Value {
    let requested = params["protocolVersion"]
        .as_str()
        .unwrap_or(SUPPORTED_PROTOCOLS[0]);
    let version = SUPPORTED_PROTOCOLS
        .iter()
        .find(|v| **v == requested)
        .copied()
        .unwrap_or(SUPPORTED_PROTOCOLS[0]);
    json!({
        "protocolVersion": version,
        "capabilities": {"tools": {"listChanged": false}},
        "serverInfo": {"name": SERVER_NAME, "version": env!("CARGO_PKG_VERSION")},
        "instructions": "Burner lifecycle gatekeeper. Call burner_next first. Mutating tools return {id,status}; reference ids instead of repeating persisted content."
    })
}

fn call(engine: &BurnerEngine, params: &Value) -> Value {
    let name = params["name"].as_str().unwrap_or_default();
    let mut args = match params.get("arguments") {
        Some(Value::Object(m)) => Value::Object(m.clone()),
        _ => Value::Object(Map::new()),
    };
    if name == "burner_blob_get" {
        args["detail"] = json!("full");
    }
    match call_tool(engine, name, &args) {
        Ok(value) => tool_result(shape(engine, value, &args), false),
        Err(err) => tool_result(json!({"error": err}), true),
    }
}

fn tool_result(value: Value, is_error: bool) -> Value {
    let text = value.to_string();
    if !is_error && value.is_object() {
        return json!({
            "content": [{"type": "text", "text": text}],
            "structuredContent": value,
            "isError": false
        });
    }
    json!({"content": [{"type": "text", "text": text}], "isError": is_error})
}
