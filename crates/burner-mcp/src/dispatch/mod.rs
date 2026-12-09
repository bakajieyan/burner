mod delegation;
mod diagnostics;
mod evidence;
mod governance;
mod lifecycle;

use burner_core::BurnerEngine;
use serde_json::Value;

type Handler = fn(&BurnerEngine, &Value) -> Result<Value, String>;

const DOMAINS: &[&[(&str, Handler)]] = &[
    lifecycle::TOOLS,
    evidence::TOOLS,
    governance::TOOLS,
    delegation::TOOLS,
    diagnostics::TOOLS,
];

pub fn call_tool(engine: &BurnerEngine, name: &str, args: &Value) -> Result<Value, String> {
    let (_, handler) = DOMAINS
        .iter()
        .flat_map(|tools| tools.iter())
        .find(|(tool, _)| *tool == name)
        .ok_or_else(|| format!("unknown tool: {name}"))?;
    handler(engine, args)
}
