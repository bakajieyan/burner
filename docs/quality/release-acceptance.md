# Release acceptance

Lifecycle status: current implementation

A Burner release is accepted when all of these hold:

1. The Burner gate G12 (release management) passes for the change. G12 needs a complete docs tree and a completeness ledger with no missing, conflicted, unknown or unverified items.
2. The release version was set with `burner_release_set`.
3. The tag was created by Release Please and the required CI jobs passed on the tagged commit (`docs/delivery/release-policy.md`).
4. `release-manifest.json` and `SHA256SUMS` are published, with build provenance attested (`docs/delivery/artifact-provenance.md`).
5. The release notes were reviewed with the `burner-internal-comms` skill.
