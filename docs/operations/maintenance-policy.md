# Maintenance policy

Lifecycle status: current implementation

- Maintenance work is a Burner change in Phase 11 (`burner-phase-maintain`). It ends at gate G15.
- G15 needs a completeness ledger with no missing, conflicted, unknown or unverified items (`docs/quality/quality-gates.md`).
- Dependencies are updated by Dependabot (`.github/dependabot.yml`), and each update is a pull request that follows the normal conventions.
- Security fixes follow `SECURITY.md`. Only the latest minor release receives fixes.
