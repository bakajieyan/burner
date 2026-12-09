---
name: burner-audit
description: Burner read-only repository audit with labelled statements. Use when onboarding a repository or for periodic review in /burner work.
---

# Burner audit

1. The audit never changes the repository. Remediation goes through a normal burner change.
2. Cover scope, inventory, architecture, dependencies, security, quality, docs, workflows, operations and analytics, as applicable.
3. Record every statement with `burner_repo_audit_record` and one label: `observed_fact`, `inference`, `recommendation`, `suspected_finding`, `verified_finding` or `accepted_exclusion`. Facts, verified findings and exclusions need `evidence_ref`.
4. Record coverage with the `burner-completeness` skill and residual uncertainty as `unknown` items.
5. Report counts per label and statement IDs only.
