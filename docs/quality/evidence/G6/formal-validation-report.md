# G6 evidence: formal validation report

Lifecycle status: current implementation

Status: `not_applicable` for external formal model checking.

Justification:
- This repository does not configure an external formal verifier (such as TLA+ or Kani); see `docs/engineering/formal-validation.md` and `docs/engineering/testing-strategy.md`.
- The change (`chg-1796839530`) adds MCP tool annotations, stdio RPC worker-pool dispatch, file-lock backoff, a control-plane worker pool, a stop hook, and documentation/packaging updates. It does not alter the phase-transition state-machine rules.
- Lifecycle state-machine invariants (strict ordering, rollback invalidation, gate evaluation) are verified by `crates/burner-mcp/tests/phases.rs` and `crates/burner-core` unit tests (`chk-0006`).
