---
name: burner-phase-dev-ci
description: Burner Phases 4-6 (TDD and trunk-based development, CI and QA, trunk validation and build; gates G3-G8). Use when burner_next reports phase 4, 5 or 6.
---

# Burner Phases 4-6

## Phase 4: TDD and trunk-based development (G3, G4)

1. Write a failing test, make it pass, refactor. Use Conventional Commits; run `burner_commit_lint` over the change's range.
2. Hide incomplete work behind a feature flag (`burner_practice_record`, practice `feature-flag`, with owner and expiry).
3. Register `commits`, `source-and-tests` and `documentation-changes`. G3 also requires the full docs tree with no stubs (`burner_docs_validate`).
4. Record local test runs with `burner_check_record` at G3.
5. For G4, register `pull-request`, `ci-report` and `review-findings`, record a passed CI check, and get an independent review (`burner-review` skill). Review depth comes from `burner_policy_effective`.

## Phase 5: CI and QA (G4, G5, G6)

Register `test-report` and `mutation-report` (G5). Register `security-report`, `validation-evidence` and `formal-validation-report` (G6). Record the checks; a formal check that does not apply is `not_applicable` with a justification. Record dependency status with practice `dependency`. CI unavailable means hold: record `unavailable` and do not advance.

## Phase 6: Trunk validation and build (G7, G8)

Register `main-regression-report` and `build-record` (G7). Register `immutable-artifact`, `artifact-digest`, `sbom`, `provenance` and `signature` (G8). An artifact mismatch, or an invalid SBOM or signature, blocks promotion.

Close each phase with `burner_gate_evaluate`, then `burner_phase_transition`.
