# Context map

Lifecycle status: current implementation

Burner's model is split into the following contexts. Each row shows which context depends on which.

| Upstream | Downstream | Relationship | Notes |
| --- | --- | --- | --- |
| Lifecycle (phases, gates) | Evidence (artifacts, checks, findings) | Customer / supplier | Gates decide which evidence counts. Evidence never changes gate rules. |
| Governance (policy, approvals, kill switches) | Lifecycle | Conformist | Gates must honor kill switches and mandatory-approval rules. |
| Control plane (signed bundle, kill switches) | Governance | Open host service | Degrades safely when unreachable. Cached kill switches stay in effect. |
| Evidence | Documentation | Shared kernel | Both use the same artifact register and digests. |
| Tracker (external items) | Lifecycle | Anticorruption layer | Only planning fields enter. Engineering-state fields are refused and recorded as conflicts. |
| Delegation (contracts, receipts) | Evidence | Customer / supplier | Receipts reference evidence by ID. They do not paste it. |
| Knowledge base | Lifecycle | Published language | Entries are read as context. Approval needs a reviewer other than the submitter. |
| Audit | All contexts | Open host service | Hash-chained log of every mutation. Read-only for other contexts. |

## Integration points (MCP surface)

- `burner_*` tools (`crates/burner-mcp/src/definitions.rs`) are the entry points for agents.
- `burner-control-plane` HTTP server (`crates/burner-control-plane/src/main.rs`) is the optional remote service, configured through `BURNER_CP_ADDR`, `BURNER_CP_DATA_DIR`, `BURNER_CP_SIGNING_KEY` and `BURNER_CP_ADMIN_TOKEN`.
