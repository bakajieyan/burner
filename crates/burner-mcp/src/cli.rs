use crate::SERVER_NAME;
use burner_core::BurnerEngine;

/// Human-only operations. Agents must never run these: a conversational yes is not an approval.
pub fn run(engine: &BurnerEngine, args: &[String]) -> i32 {
    let result = match args[0].as_str() {
        "--version" | "version" => Ok(format!("{SERVER_NAME} {}", env!("CARGO_PKG_VERSION"))),
        "approval" => approval(engine, args),
        "execution" => execution(engine, args),
        _ => Err("usage: burner-mcp [--version | approval ... | execution ...]; with no arguments it serves MCP over stdio".into()),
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
