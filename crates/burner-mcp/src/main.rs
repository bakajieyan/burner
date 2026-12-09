//! Burner MCP server: JSON-RPC 2.0 over stdio (one message per line).

mod args;
mod cli;
mod definitions;
mod dispatch;
mod rpc;
mod shaping;
mod state_view;

use burner_core::BurnerEngine;
use std::path::PathBuf;

const SERVER_NAME: &str = "burner-mcp";

fn workspace() -> PathBuf {
    std::env::var("BURNER_WORKSPACE")
        .ok()
        .filter(|w| !w.trim().is_empty() && !w.contains("${"))
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let engine = BurnerEngine::from_env(workspace());
    if !args.is_empty() {
        std::process::exit(cli::run(&engine, &args));
    }
    rpc::serve(&engine);
}
