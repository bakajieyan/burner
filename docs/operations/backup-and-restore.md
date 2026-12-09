# Backup and restore

Lifecycle status: proposed future architecture

No backup job is defined.

Manual procedure for the control plane, if a backup is needed: stop the service, copy the `BURNER_CP_DATA_DIR` directory, and start the service again. Keep the copy private, because it holds signed policy and audit metadata.

Per-workspace state is backed up with the workspace itself, since `.burner/` lives inside it.
