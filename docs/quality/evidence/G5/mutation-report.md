# G5 evidence: mutation report

Lifecycle status: current implementation

Tool: `cargo-mutants 27.1.0`

Command: `cargo mutants -p burner-mcp -f crates/burner-mcp/src/definitions.rs --timeout 30 --no-shuffle -- --test protocol`

Scope: targeted mutation testing of the MCP tool-annotation logic added in `crates/burner-mcp/src/definitions.rs`, executed against `crates/burner-mcp/tests/protocol.rs`.

| Metric | Value |
| --- | ---: |
| Mutants found | 14 |
| Caught | 13 |
| Missed | 1 |
| Unviable / Timeout | 0 |
| Mutation score | 92.9% |

Missed mutant:
- `crates/burner-mcp/src/definitions.rs:14:9`: replace `||` with `&&` in `annotations` (the `idempotentHint` branch for read-only vs. explicitly idempotent tools).

Note: full-workspace mutation testing is tracked as a future practice in `docs/engineering/mutation-testing.md`.
