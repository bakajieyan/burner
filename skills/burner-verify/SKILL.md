---
name: burner-verify
description: Burner independent verification of claimed work against recorded evidence. Use before evaluating a gate whose checks were produced by someone else, or before raising a maturity level to 4.
---

# Burner verify

1. Choose the checks the claim depends on, scoped by project profile (library, web app, API service, distributed system, data platform, embedded, security-sensitive, infrastructure).
2. Re-run them yourself or through `burner-verifier`. Record each with `burner_check_record` and the exact command; anything not run is recorded in its real state, never as `passed`.
3. Run `burner_gate_evaluate` and fix the listed reasons. There is no waiver path.
4. Record the conclusion with `burner_evidence_record`, kind `independent-verification`.
5. Report the verdict, check IDs and what was not run, with reasons.
