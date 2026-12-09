# Contract testing

Lifecycle status: current implementation

Current, partial coverage:

- JSON contracts are validated with `burner_json_validate` against a JSON Schema subset (`crates/burner-core/src/schema.rs`). Example: `docs/architecture/schemas/next-step.schema.json`.
- The MCP surface is tested by `crates/burner-mcp/tests/protocol.rs`, which pins annotations and `structuredContent`.
- The external contracts are described in `docs/architecture/api-contracts.md`.

Not in place: consumer-driven contract tests between the plugin and the control plane. Proposed for a later change.
