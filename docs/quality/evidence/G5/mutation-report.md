# G5 evidence: mutation report

Lifecycle status: current implementation

Tool: `cargo-mutants 27.1.0`

Command: `cargo mutants -p burner-mcp -f crates/burner-mcp/src/definitions.rs --timeout 30 --no-shuffle -- --test protocol`

Scope: targeted mutation testing of the MCP tool-annotation logic in `crates/burner-mcp/src/definitions.rs`, executed against `crates/burner-mcp/tests/protocol.rs`.

First run (before the fix): 14 mutants, 13 caught, 1 missed. The missed mutant was `definitions.rs:14:9`, replacing `||` with `&&` in `annotations` (the `idempotentHint` expression). The protocol test asserted `readOnlyHint` and `openWorldHint` only.

Fix: `protocol.rs` now asserts `idempotentHint` for `burner_docs_scaffold` (expected `true`) and `burner_assumption_record` (expected `false`).

Second run (after the fix): 14 mutants, 14 caught, 0 missed. Mutation score 100% for this file.

Scope limit: this covers one file only. Mutation testing for the rest of the workspace is not yet configured (`docs/engineering/mutation-testing.md`).
