# Domain events

Lifecycle status: current implementation

Burner does not publish domain events to a bus. Its state changes are recorded as audit events in the hash-chained log. The full list and fields are in `docs/architecture/event-taxonomy.md`.

Domain-level facts that matter to the model:

- A phase transition happened (`phase_transition`).
- A gate evaluation was recorded (`gate_evaluate`).
- An artifact was registered or a check was recorded (`artifact_register`, `check_record`).
- A mandatory-approval operation was staged (`approval_stage`).
