---
name: burner-review
description: Burner independent layered review with structured findings, deduplication and bounded convergence. Use for G4 review, design review or security review in /burner work.
---

# Burner review

1. Use a reviewer that did not write the change: `burner-reviewer` under a `burner_worker_contract_create` contract, or a separate pass by the primary agent.
2. Review in layers: correctness, tests, security and trust boundaries, data and migrations, operations, docs.
3. Record each issue with `burner_finding_record` and every field: severity, confidence, evidence, affected resource, explanation, reproduction and recommended resolution. Pass `review_round`. Re-reporting the same `dedup_key` updates the finding.
4. After fixes, resolve findings with `status: "resolved"` and `resolution_evidence` (check or evidence IDs). Rounds beyond the policy limit escalate and stay blocking.
5. Record a `review` evidence record for G4.
6. Report the verdict, finding IDs and blocking count only. Never restate finding bodies.
