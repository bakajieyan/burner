# Artifact provenance

Lifecycle status: current implementation

For every release, `release.yml` produces:

- `release/SHA256SUMS`: SHA-256 digests of every release asset.
- `release/release-manifest.json`: tag, commit, CI run URL, and the digest list.
- Build provenance attestations over `release/*` (`actions/attest`).

Verification: check the attestation and compare the asset digest with `SHA256SUMS`. The manifest must name the same commit the tag points at.
