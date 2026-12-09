# Artifact signing

Lifecycle status: current implementation

- Windows binaries are signed with `signtool` (SHA-256, timestamped) in the `release-signing` environment, when the signing certificate secret is set.
- macOS binaries are signed with a Developer ID, notarized and stapled into a `.dmg`, when the certificate secret is set.
- Without signing secrets, the binaries ship unsigned. The release workflow does not fail for that reason.
- Signing secrets are held in GitHub, never in the repository (`SECURITY.md`).
- Build provenance attestation is separate from code signing (`docs/delivery/artifact-provenance.md`).
