# Deprecation policy

Lifecycle status: proposed future architecture

No feature has been deprecated in this repository yet.

Proposed rules:

- A tool, field, environment variable or document is marked deprecated before it is removed. The deprecation is recorded with `burner_practice_record` (practice `deprecation`) and an ADR under `docs/architecture/decisions/`.
- Removal happens in a later minor release, and the release notes name the replacement (see `docs/delivery/changelog-policy.md`).
- Breaking changes use `!` or a `BREAKING CHANGE:` footer in the Conventional Commit, as `docs/engineering/conventional-commits.md` requires.
- A document describing removed behavior is labelled `deprecated behavior`.
