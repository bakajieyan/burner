---
name: burner
description: Run the strict Burner lifecycle (Phases 1-11, gates G0-G15) for the current change. Burner identifies the phase and next step itself; no questions, no approval pauses.
---

# /burner

Burner, a BAKA product, walks one change at a time through its strict engineering lifecycle. The text after `/burner` is the request. With no text, continue the active change.

1. **Identify.** Call `burner_next`. If no change exists, call `burner_init` with a short `change_id` and a title taken from the request. Load the skill that `burner_next` returns (`burner-phase-discovery-spec`, `burner-phase-dev-ci`, `burner-phase-release-prod` or `burner-phase-maintain`).
2. **Never block.** Ask no questions and wait for no approvals. Resolve every ambiguity with `burner_assumption_record` and keep going.
3. **Walk the phase continuously.** Produce each artifact the phase's gates list in `burner_next`, register it with `burner_artifact_register`, and record every check you actually ran with `burner_check_record` and its command. Run `burner_gate_evaluate` for each gate, then `burner_phase_transition`. Keep looping `burner_next` across consecutive phases in the same turn without pausing between phases until Phase 11 completes (`mode: "complete"`). Stop early only on an active kill switch or a hard hold (a gate that genuinely requires a human-executed staged approval or an unavailable runtime/CI — never fabricate a `passed` check to bypass a hold).
4. **When a gate blocks,** fix the listed reasons and re-evaluate. There is no waiver path. Use `mode: "rollback"` (with a reason) or `mode: "roll_forward"` to recover; both invalidate later evidence.
5. **Stage irreversible operations.** Production deployments, destructive database operations, irreversible deletion, financial transactions, credential or access changes, security-policy exceptions and external publication are never executed by the agent. Stage them with `burner_approval_stage`, which writes `.burner/staged/<id>.json` with `status: "staged_for_human_execution"`, then continue.
6. **Kill switches.** If `burner_killswitch_check` or a gate reports one, stop the affected work and report its ID.
7. **Delegate only when it pays.** Follow the `burner-delegation` rule.

## Final message

Report only what is not already persisted, in this shape:

- `Result: <phase reached / gate status>. Recorded <IDs>.`
- `Checks: ran <check IDs>. Not run: <name and reason>.`
- `Staged for human execution: <approval IDs and manifest paths>` (if any).
- Operational notes (tool retries, degraded control plane).

Never paste finding bodies, check output, artifact contents or anything else a burner tool already recorded. Reference the ID.
