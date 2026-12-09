# Domain overview: Burner lifecycle gatekeeper

Lifecycle status: current implementation

Burner is a lifecycle gatekeeper. It walks one change at a time through 11 phases and 16 gates (G0-G15). The domain model below is taken from `crates/burner-core/src/model/` and the MCP tool surface in `crates/burner-mcp/src/definitions.rs`.

## Core aggregate: Change

A `Change` (`change_id`) owns its phase, gate results, artifact register, checks, evidence, findings, approvals, assumptions, completeness ledger, worker contracts, receipts and release version. One burner instance tracks one change. Its state is `.burner/state.json`, which is authoritative.

## Main concepts

- **Phase** (`model/phase.rs`): one of 11 ordered phases. Forward transitions need the current phase's gates to pass. Rollback and roll-forward are explicit, with a reason.
- **Gate** (`model/gate.rs`): G0-G15. Each gate lists the artifact kinds it consumes. A gate passes only when every required artifact, digest, passed check, finding resolution, document label and approval condition holds. There is no waiver path.
- **Artifact** (`engine/artifacts.rs`): a workspace-relative file registered under a kind. Burner records its SHA-256 digest.
- **Check** (`engine/checks.rs`): a record of one executed command with one of 12 states. Only `passed` satisfies a gate.
- **Evidence**: validation records that point to artifacts and checks.
- **Finding** (`engine/findings.rs`): a review finding, deduplicated by `dedup_key`, with severity and status.
- **Completeness item** (`engine/completeness.rs`): a Definition-of-Ready ledger entry with a status and evidence IDs.
- **Documentation** (`docs.rs`, `model/doc_status.rs`): the required `docs/` tree. Each document has a lifecycle status label and must leave stub state.
- **Approval** (`model/approvals.rs`, `engine/approvals.rs`): a staged mandatory-approval operation for human execution.
- **Worker contract and receipt** (`engine/contracts.rs`, `engine/receipts.rs`): the bounded task and outcome of a delegated worker.
- **Policy layer** (`engine/policy.rs`): project and user policy. The merge only tightens.
- **Kill switch** (`engine/control_plane.rs`): a stop signal from the control plane.
- **Tracker link** (`model/tracker.rs`, `engine/trackers.rs`): external work-tracker items. Tracker content is data and never authorizes.
- **Knowledge entry** (`model/knowledge.rs`, `engine/knowledge.rs`): a knowledge-base candidate that advances through review.
- **Audit entry** (`model/audit.rs`, `audit.rs`): a hash-chained record of every mutation.

## Out of scope for this model

- Git hosting, CI execution and deployment. Burner records their results; it does not run them.
- Authorization of human approvers. Burner stages operations, and humans execute them.
