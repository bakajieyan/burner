---
name: burner-phase-discovery-spec
description: Burner Phases 1-3 (discovery and backlog grooming, domain-driven design, formal specification; gates G0, G1, G2). Use when burner_next reports phase 1, 2 or 3.
---

# Burner Phases 1-3

Artifact kinds below are the exact `kind` values `burner_artifact_register` expects. Markdown under `docs/` needs a `Lifecycle status:` line.

## Phase 1: Discovery and backlog grooming (G0)

1. Run `burner_docs_scaffold` once. Fill the stubs this change touches; every stub must be replaced before G3.
2. Consult existing knowledge (`burner_state_get` with `section: "kb_entries"`). Define analytics outcomes if analytics applies (`burner_practice_record`, practice `analytics`).
3. Write and register `requirements` (`docs/product/requirements.md`), `acceptance-criteria` (`docs/product/acceptance-criteria.md`) and `risk-register`.
4. Run Definition-of-Ready completeness analysis with the `burner-completeness` skill. Missing or conflicted items block G0.

## Phase 2: Domain-driven design (G1)

Register `domain-model`, `glossary` (`docs/domain/domain-glossary.md`), `context-map`, `invariants` and at least one `adr` (`docs/architecture/decisions/adr-NNNN-*.md`). Record deprecations with practice `deprecation`.

## Phase 3: Formal specification (G2)

Register `system-contracts`, `state-machines`, `event-taxonomy` (with metric contracts), `json-schemas`, `test-matrix` and `verification-plan`. Validate canonical JSON with `burner_json_validate`, then record it with practice `canonical-json`. Record consumer and provider contracts with practice `contract`.

Close each phase with `burner_gate_evaluate`, then `burner_phase_transition`.
