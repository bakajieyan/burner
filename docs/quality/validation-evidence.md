# Validation evidence

Lifecycle status: current implementation

Evidence that a gate counts is one of:

- **Artifacts**: files registered with `burner_artifact_register`. Burner records the SHA-256 digest and re-checks it at gate time.
- **Checks**: commands recorded with `burner_check_record` in one of 12 states. Only `passed` satisfies a gate. The command text is recorded with the check.
- **Evidence records**: `burner_evidence_record`, with a kind. Kind `review` counts toward review depth. Kind `independent-verification` is needed for maturity level 4 and above.
- **Findings**: `burner_finding_record`. Blocking findings must be resolved, with resolution evidence.
- **JSON validation checks**: `burner_json_validate` against a schema in the closed subset (`crates/burner-core/src/schema.rs`).

Evidence recorded for a gate is invalidated by a rollback or roll-forward that targets an earlier phase.
