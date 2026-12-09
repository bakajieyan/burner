# Formal validation

Lifecycle status: proposed future architecture

No formal proof or model checking is performed in this repository. The state machines are documented in `docs/architecture/state-machines.md`, and the gate and transition rules are covered by tests.

Proposed: model check the phase and gate state machine (no skip, no rollback past evidence) when the state model changes. Record results as a `formal-validation-report` artifact.
