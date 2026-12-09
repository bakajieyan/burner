# Mutation testing

Lifecycle status: proposed future architecture

Not in use. No mutation tool is configured in this repository, and the Phase 6 `mutation-report` artifact has not been produced.

Proposed:

- Run a mutation tool against `burner-core` gate and transition logic first, since those rules must not weaken.
- Record the score as a `test-report` or `mutation-report` artifact for the gate that requires it.
- Treat surviving mutants in gate logic as findings, not as acceptable.
