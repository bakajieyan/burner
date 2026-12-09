---
name: burner-completeness
description: Burner completeness and blind-spot analysis for Definition of Ready (G0), pre-release (G12) and maintenance (G15). Use when asking what scope has not been addressed.
---

# Burner completeness

1. Pick applicable dimensions: scope, requirements, functional behavior, quality attributes, architecture, interfaces, dependencies, data, security, failure behavior, operations, lifecycle, testing, evidence, governance, human factors, evolution, economics.
2. Use methods that fit: traceability, dependency-graph, data-flow and trust-boundary analysis, threat modeling, FMEA, fault trees, pre-mortem, scenarios, failure injection, assumption inversion. Run independent analyses separately so one does not anchor another.
3. Record each item with `burner_completeness_assess`. `covered` and `partial` need evidence IDs; without evidence an item is `unknown` or `unverified`. Keep correctness, completeness and adequacy notes separate.
4. Blocking: missing and conflicted items block G0; missing, conflicted, unknown and unverified items block G12 and G15.
5. Report counts per status and item IDs only.
