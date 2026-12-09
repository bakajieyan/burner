# G3 evidence: source and tests changed

Lifecycle status: current implementation

Source:

- `crates/burner-mcp/src/definitions.rs`: `annotations` on every tool definition.
- `crates/burner-mcp/src/rpc.rs`: `structuredContent` on successful object results.

Tests:

- `crates/burner-mcp/tests/protocol.rs`: pins annotations on all tools, the hint values of three tools, `structuredContent` on success, and its absence on error.

Scripts:

- `scripts/install-local.sh`: POSIX installer. Syntax checked with `sh -n` using the POSIX shell bundled with Git for Windows (exit 0). Not yet executed on a Linux or macOS host (`docs/quality/verification-plan.md`, VP-004).

Executed check: `chk-0003` (fmt, clippy, workspace tests including `protocol.rs`, structure-check; passed).
