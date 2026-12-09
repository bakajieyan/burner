# Event taxonomy

Lifecycle status: current implementation

Every state mutation in Burner is recorded in a hash-chained audit log (`crates/burner-core/src/audit.rs`). Each entry has `seq`, `timestamp`, `event`, `prev_hash` and `hash`. The event names below are the `event` values passed to the engine's `mutate` calls.

## Event names

| Event | Producer | Meaning |
| --- | --- | --- |
| `assumption_record` | `lifecycle.rs` | An ambiguity was resolved without asking. |
| `artifact_register` | `artifacts.rs` | An artifact path and SHA-256 digest were registered for a gate. |
| `evidence_record` | `artifacts.rs` | Validation evidence was recorded for a gate. |
| `check_record` | `checks.rs` | A check was recorded in one of 12 states. |
| `gate_evaluate` | `gates.rs` | A gate was evaluated. The result is persisted. |
| `phase_transition` | `transitions.rs` | A forward, rollback, roll-forward or complete move occurred. |
| `finding_record` | `findings.rs` | A review finding was recorded or updated. |
| `receipt_record` | `receipts.rs` | A worker receipt was reconciled against its contract. |
| `worker_contract_create` | `contracts.rs` | A worker contract was created. |
| `approval_stage` | `approvals.rs` | A mandatory-approval operation was staged for human execution. |
| `approval_decision` | `approvals.rs` | An approval decision was recorded. |
| `approval_execution` | `approvals.rs` | A human execution of an approved action was recorded. |
| `practice_record` | `practice.rs` | An engineering-practice record was stored. |
| `policy_layer_set` | `policy.rs` | The project or user policy layer was set. |
| `release_version_set` | `release.rs` | The Semantic Version for the change was set. |
| `control_plane_sync` | `control_plane.rs` | The control plane was synced (bundle fetch and audit flush). |
| `tracker_link` | `trackers.rs` | A tracker item was linked. |
| `tracker_intake` | `trackers.rs` | Tracker fields were ingested or refused as conflicts. |
| `kb_submit` | `knowledge.rs` | A knowledge-base candidate was submitted. |
| `kb_advance` | `knowledge.rs` | A knowledge-base entry advanced a stage. |
| `maturity_record` | `knowledge.rs` | A maturity level was recorded per discipline. |
| `completeness_assess` | `completeness.rs` | A completeness-ledger item was upserted. |
| `repo_audit_record` | `completeness.rs` | A labelled audit statement was recorded. |

Guard events (`Engine::guard`) record blocks by guard identifier. `burner_guard_report` counts them.

## Audit entry fields

| Field | Type | Meaning |
| --- | --- | --- |
| `seq` | integer | Monotonic sequence number. |
| `timestamp` | string | Time of the mutation. |
| `event` | string | One of the event names above. |
| `prev_hash` | string | Hash of the previous entry. |
| `hash` | string | Hash of this entry. |

`burner_audit_tail` validates the chain. A broken chain is reported.

## Metric contracts

No metric names or metric schemas are defined in the source. Analytics practice does not apply to this change in Phase 1 (see `docs/product/requirements.md`, out of scope). If metrics are added, they must be recorded here before use.
