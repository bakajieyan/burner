# Testing strategy

Lifecycle status: current implementation

| Layer | Location | Scope |
| --- | --- | --- |
| Unit | `crates/*/src/` (`#[cfg(test)]`) | Engine rules, model tables, schema subset, audit chain, time and crypto helpers |
| Integration (MCP) | `crates/burner-mcp/tests/` | Phase walks, rollback, environments, practices, delegation, conventions, check integrity, protocol (annotations and `structuredContent`) |
| End to end (control plane) | `crates/burner-control-plane/tests/e2e.rs` | Signed bundles, admin auth, audit ingest, kill switches, offline sync |
| Structure | `tools/structure-check` | Complexity, nesting, file and function limits |

The exact suites and counts are in `docs/quality/test-matrix.md`. Gaps and planned tests are listed there.

Not in place yet: mutation testing (`docs/engineering/mutation-testing.md`), property-based testing (`docs/engineering/property-based-testing.md`) and formal validation (`docs/engineering/formal-validation.md`).
