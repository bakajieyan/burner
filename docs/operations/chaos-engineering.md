# Chaos engineering

Lifecycle status: proposed future architecture

Not in use. Failure behavior that is tested today:

- Offline sync keeps a cached kill switch in effect, and an expired cache falls back to the baseline policy but still honors a kill switch (control-plane e2e tests).

Proposed experiments are recorded with `burner_practice_record` (practice `chaos-experiment`), which requires a hypothesis and blast radius.
