# Monitoring and alerting

Lifecycle status: current implementation

What exists:

- The control plane writes structured JSON service events for startup (`listening`) and bind failure (`bind_failed`) (`crates/burner-control-plane/src/event.rs`).
- `GET /health` reports service health (`docs/architecture/api-contracts.md`).
- `GET /v1/audit/verify` checks the audit chain.
- In a workspace, `burner_audit_tail` shows the last entries and whether the hash chain is valid, and `burner_guard_report` counts blocks by guard.

What does not exist: alerting, dashboards or metric export.
