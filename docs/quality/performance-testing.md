# Performance testing

Lifecycle status: proposed future architecture

No performance tests or budgets exist for `burner-mcp` or `burner-control-plane`. The only response budget is in the MCP integration helper: summary responses are capped at about 2,000 tokens and full responses at about 8,000 tokens (`crates/burner-mcp/tests/common/mod.rs`).

Proposed: measure `burner_next` and `burner_gate_evaluate` latency on a change with a full audit chain, and record the numbers as a `test-report` artifact.
