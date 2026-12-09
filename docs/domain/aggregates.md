# Aggregates

Lifecycle status: current implementation

| Aggregate root | Identity | Owns | Invariants |
| --- | --- | --- | --- |
| Change (burner state) | `change_id` | Current phase, transitions, gate evaluations, artifacts, checks, evidence, findings, approvals, assumptions, completeness items, worker contracts, receipts, release version, completed flag | `docs/domain/invariants.md` INV-001 to INV-010 |
| Worker contract | Contract ID (`wc-*`) | Role, objective, owned paths, required checks, lease | A writer contract owns at least one path. Overlapping owned paths need isolated worktrees. |
| Approval record | Approval ID | Category, action, resource, revision, decision | Staged by the agent. Only a human execution moves it on. |
| Knowledge entry | Entry ID | Title, provenance, stage | Stage moves only along the transitions in `engine/knowledge.rs`. |

Aggregates reference each other by ID only. An artifact is referenced from a gate by its kind and digest, not by a pointer.
