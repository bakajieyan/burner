# Rollback policy

Lifecycle status: current implementation

Two different things are called rollback.

1. **Burner change rollback.** `burner_phase_transition` with `mode: rollback` moves a change to an earlier phase, with a reason. It invalidates evidence recorded for later gates. `roll_forward` moves a change from Phase 7 or later back to Phase 4 for a fix. Both invalidate later evidence (`docs/architecture/state-machines.md`).
2. **Release rollback.** Tags are never moved (`CONTRIBUTING.md`). A bad release is fixed by a new version. Users who need the previous version reinstall the previous release asset.
