---
name: burner-phase-maintain
description: Burner Phase 11 (maintenance and improvement; gate G15) and change completion. Use when burner_next reports phase 11.
---

# Burner Phase 11: Maintenance and improvement (G15)

1. Register `maintenance-record`, `runbook`, `improvement-backlog` and `knowledge-entry`. If an `incident-report` exists, a `postmortem` (blameless, with tracked actions) is required. Write postmortems and maintenance announcements per `burner-internal-comms`.
2. Feed verified lessons back with `burner_kb_submit`, then `burner_kb_advance` one stage at a time. Approval needs a reviewer other than the submitter; single-incident guesses never become standards.
3. Remove or renew expired feature flags (practice `feature-flag`, lifecycle `flag-removal`); an expired flag blocks G15.
4. Record modernization or retirement plans with practice `modernization` or `retirement` and maturity with `burner_maturity_record`. Documentation alone never reaches level 3.
5. Run maintenance completeness with the `burner-completeness` skill.
6. Run `burner_gate_evaluate` for G15, then `burner_phase_transition` with `mode: "complete"`. The next change starts with `burner_init`.
