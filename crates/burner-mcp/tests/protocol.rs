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
