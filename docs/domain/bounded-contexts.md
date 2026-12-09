# Bounded contexts

Lifecycle status: current implementation

Each context owns its own records and rules. Cross-context links are by ID only. The relationships are in `docs/domain/context-map.md`.

| Context | Owns | Entry points |
| --- | --- | --- |
| Lifecycle | Change state, current phase, gate evaluations, transitions | `burner_next`, `burner_gate_evaluate`, `burner_phase_transition` |
| Evidence | Artifacts, checks, evidence records, findings | `burner_artifact_register`, `burner_check_record`, `burner_evidence_record`, `burner_finding_record`, `burner_json_validate` |
| Governance | Policy layers, approvals (staged), kill switches, release version | `burner_policy_layer_set`, `burner_approval_stage`, `burner_killswitch_check`, `burner_release_set` |
| Delegation | Worker contracts and receipts | `burner_worker_contract_create`, `burner_worker_contract_get`, `burner_receipt_record` |
| Documentation | Required docs tree, lifecycle labels | `burner_docs_scaffold`, `burner_docs_validate` |
| Practices | Engineering-practice records with required fields | `burner_practice_record` |
| Knowledge and trackers | Knowledge-base entries, maturity, tracker links | `burner_kb_submit`, `burner_kb_advance`, `burner_maturity_record`, `burner_tracker_link`, `burner_tracker_intake`, `burner_tracker_sync` |
| Audit and control plane | Audit chain, sync with the control plane | `burner_audit_tail`, `burner_control_plane_sync` |
