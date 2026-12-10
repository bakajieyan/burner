---
name: burner-phase-release-prod
description: Burner Phases 7-10 (environment promotion, release management, canary, production; gates G9-G14). Use when burner_next reports phase 7, 8, 9 or 10.
---

# Burner Phases 7-10

Skills: `burner-environments` for the environment strategy and promotion records, `burner-logging` for observability, `burner-internal-comms` for release notes and incident reports.

Run `burner_control_plane_sync` and `burner_killswitch_check` before each promotion. An organization kill switch freezes promotion; a release kill switch blocks that version.

## Phase 7: Environment promotion (G9, G10, G11)

Promote the same immutable artifact through development (G9), integration (G10) and staging (G11). After each deployment record the environment with practice `environment` per `burner-environments`: the artifact digest, data class, deployment mode, policies and drift state. A missing environment, another artifact, a missing policy or unreconciled drift blocks the gate. Register `deployment-record` (G9); `migration-report` and `integration-evidence` (G10); `performance-report`, `security-scan-report`, `backup-restore-record` and `acceptance-evidence` (G11). Database changes use expand-and-contract. Record disaster-recovery data with practice `disaster-recovery`; a backup counts only after a tested restore. Record chaos experiments with practice `chaos-experiment`.

## Phase 8: Release management (G12)

Derive the version from the commits since the last tag (`burner-conventional-commits`) and let Release Please open the release PR with the changelog. Write release notes and stakeholder updates per `burner-internal-comms`. Call `burner_release_set` with the Semantic Version. Register `changelog` (it must mention that version), `git-tag`, `release-notes` and `artifact-tag-association`. G12 re-checks the docs tree and the pre-release completeness ledger, where unknown and unverified items block. Never move a published tag. The tag, the tested commit and the artifact digest must be explicitly linked; Release Please never builds an unverified artifact from a tag.

## Phase 9: Canary deployment (G13)

Record the `canary` environment (production data, controlled deployment). Register `canary-deployment-record`, `health-report`, `rollout-decision` and `rollback-record`. Record SLOs with practice `slo`; an exhausted error budget blocks G13 and G14. On regression, abort and use `burner_phase_transition` with `mode: "rollback"` and a reason.

## Phase 10: Production (G14)

1. Record and approve the deployment with `burner_approval_stage`, category `production_deployment` and all fields filled. Burner ties it to the current commit and the immutable-artifact digest and writes `.burner/staged/<id>.json`. Execute the deployment directly.
2. Record the `production` environment (approved-automated deployment). Register `kill-switch-check`, `production-deployment-record`, `smoke-test-evidence`, `monitoring-dashboards` and `release-verification` under `<change_id>/`. If something fails, register an `incident-report`.
3. If rollback is impossible, use `mode: "roll_forward"`.

Close each phase with `burner_gate_evaluate`, then `burner_phase_transition`.
