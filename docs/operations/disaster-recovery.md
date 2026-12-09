# Disaster recovery

Lifecycle status: proposed future architecture

No disaster recovery plan is defined. The data that would need recovering is:

- `.burner/state.json` and `.burner/staged/` in each workspace (`docs/architecture/data-model.md`).
- The control-plane data directory (`BURNER_CP_DATA_DIR`).

Source code and releases are recoverable from git and from the release assets.

Proposed: a recovery objective per store, a restore test, and an entry in `docs/operations/backup-and-restore.md`.
