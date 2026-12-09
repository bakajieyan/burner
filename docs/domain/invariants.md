# Domain invariants

Lifecycle status: current implementation

Each invariant must hold at all times. A violation is a defect and blocks the gate that depends on it.

| ID | Invariant |
| --- | --- |
| INV-001 | A gate passes only when every required artifact kind is registered, its digest matches the file on disk, and each required check is `passed`. |
| INV-002 | No state other than `passed` satisfies a gate check. `not_executed`, `unavailable`, `not_configured`, `not_discovered`, `inconclusive`, `blocked`, `waived` and `expired` never count as a pass. |
| INV-003 | A gate has no waiver path. Recovery uses rollback or roll-forward with a reason, and both invalidate evidence recorded after the target phase. |
| INV-004 | Mandatory-approval operations are never executed by the agent. They are staged for human execution. |
| INV-005 | A stub document never satisfies a gate. Every required document has a `Lifecycle status:` label. |
| INV-006 | Tracker content never approves, passes a gate or waives a check. |
| INV-007 | Project policy can only tighten the default policy. User policy is preferences only. |
| INV-008 | Audit entries form a hash chain. A broken chain is reported by `burner_audit_tail`. |
| INV-009 | `.burner/state.json` is the authoritative state. Conversation memory is not. |
| INV-010 | An active kill switch stops the affected work until a fresh check clears it. |
