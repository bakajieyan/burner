# State machines

Lifecycle status: current implementation

Sources: `crates/burner-core/src/model/phase.rs`, `crates/burner-core/src/engine/transitions.rs`, `crates/burner-core/src/engine/gates.rs`, `crates/burner-core/src/model/approvals.rs`, `crates/burner-core/src/model/knowledge.rs`, `crates/burner-core/src/model/governance.rs`.

## 1. Change phase

States: Phase 1 to Phase 11. A change starts in Phase 1 and ends when `completed` is set.

| Phase | Name | Exit gates |
| --- | --- | --- |
| 1 | Discovery and backlog grooming | G0 |
| 2 | Domain-driven design | G1 |
| 3 | Formal specification | G2 |
| 4 | TDD and trunk-based development | G3, G4 |
| 5 | CI and QA | G4, G5, G6 |
| 6 | Trunk validation and build | G7, G8 |
| 7 | Environment promotion | G9, G10, G11 |
| 8 | Release management | G12 |
| 9 | Canary deployment | G13 |
| 10 | Production | G14 |
| 11 | Maintenance and improvement | G15 |

Transitions:

- `forward`: moves to the next phase only. It requires every exit gate of the current phase to pass. The target phase, if given, must equal the next phase.
- `complete`: allowed only from Phase 11, and only when G15 passes. Sets `completed`.
- `rollback`: moves to an earlier phase, with a `target_phase` and a `reason`.
- `roll_forward`: allowed from Phase 7 or later. It moves to Phase 4 with a `reason`.
- Rollback and roll-forward invalidate gate evaluations for every gate at or after the target phase. They also mark artifacts and checks of those gates as superseded.
- A completed change accepts no further transitions.
- A forward move is refused while an organization kill switch is active and the target phase is 7 to 10.

## 2. Gate evaluation

Each gate evaluates to `passed` or not passed, with a list of reasons. Reasons include missing artifact kinds, unresolved blocking findings, failing or missing checks, missing docs, and active kill switches. There is no waiver path.

Check requirement (from `requires_executed_check`): G0, G1, G2, G12 and G15 do not require an executed check. Every other gate needs at least one `passed` check. Exception: G6 also passes when a `not_applicable` check is justified.

## 3. Check state

Twelve states: `not_applicable`, `not_discovered`, `unavailable`, `not_configured`, `not_executed`, `running`, `passed`, `failed`, `inconclusive`, `blocked`, `waived`, `expired`.

- Only `passed` satisfies a gate check.
- `not_applicable` is recorded as a note, not a pass.
- Every other state is a gate reason: `check <id> (<name>) is <state> (only passed satisfies a gate)`.
- `failed` and `inconclusive` may be quarantined. A quarantine with an unexpired `expires_at` downgrades the reason to a note. A quarantine that has expired no longer applies.

## 4. Approval decision

States: `staged_for_human_execution` (initial, set by `burner_approval_stage`), `approved`, `rejected`, `expired`.

- The agent only stages. Execution is recorded as a separate `approval_execution` event by a human.
- The approval record carries the category, the exact action and resource, and a revision. It is tied to the artifact digest where one is given.

## 5. Knowledge-base entry (`KbStage`)

Stages: `Candidate`, `Extracted`, `UnderReview`, `Approved`, `Published`, `Rejected`, `Archived`, `Superseded`, `Deprecated`, `Withdrawn`.

Terminal states: `Rejected`, `Archived`, `Superseded`, `Deprecated`, `Withdrawn`.

Transitions confirmed in `knowledge.rs`:

- `Candidate` to `Extracted`
- `UnderReview` to `Approved`
- `UnderReview` to `Rejected`
- `Approved` to `Published`
- `Candidate` to `Published` is refused.
- Nothing leaves a terminal state.

Transitions not listed here are defined in `can_transition_to` and are not reproduced in this document. They must be read from that function before the document is approved.

## 6. Worker contract status

Source: `ContractStatus` in `crates/burner-core/src/model/delegation.rs` (serialized `snake_case`) and reconciliation in `crates/burner-core/src/engine/receipts.rs`.

States: `active`, `completed`, `discrepant`, `lease_expired`.

Transitions:

- Created as `active` by `burner_worker_contract_create` with a `lease_expires_at` deadline, `owned_paths`, and `required_checks`.
- On `burner_receipt_record`, the receipt is reconciled against git changes, `owned_paths`, `required_checks`, and lease expiry:
  - `active` → `lease_expired` when the lease has expired.
  - `active` → `discrepant` when out-of-scope, unconfirmed, or unclaimed file changes are detected or required checks are unaccounted for.
  - `active` → `completed` when reconciliation is clean and every required check is accounted for.

## 7. Organization kill switch scope

`KillSwitchScope::Org` freezes promotion. It does not stop evidence recording. Cached switches stay in effect until a fresh check clears them.
