# Subdomains

Lifecycle status: current implementation

| Subdomain | Type | Why | Code |
| --- | --- | --- | --- |
| Lifecycle and gates | Core | This is what Burner is for: phases, gate rules, and the no-waiver policy. | `crates/burner-core/src/model/phase.rs`, `model/gate.rs`, `engine/gates.rs`, `engine/transitions.rs` |
| Evidence | Supporting | Artifacts, digests, checks and evidence records that gates consume. | `engine/artifacts.rs`, `engine/checks.rs`, `engine/findings.rs` |
| Governance | Supporting | Policy layers, mandatory approvals, kill switches. | `engine/policy.rs`, `engine/approvals.rs`, `engine/control_plane.rs` |
| Delegation | Supporting | Worker contracts and receipts for subagents. | `engine/contracts.rs`, `engine/receipts.rs` |
| Documentation | Supporting | The required `docs/` tree and lifecycle labels. | `docs.rs`, `model/doc_status.rs` |
| Audit | Generic | Hash-chained log of mutations. | `audit.rs` |
| Trackers and knowledge base | Generic | External item links and reusable knowledge. | `engine/trackers.rs`, `engine/knowledge.rs` |
| MCP and HTTP surfaces | Generic | Transport only. | `crates/burner-mcp`, `crates/burner-control-plane` |
