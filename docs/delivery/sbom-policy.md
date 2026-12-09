# SBOM policy

Lifecycle status: proposed future architecture

No software bill of materials is generated today. `Cargo.lock` is committed and Dependabot is configured (`.github/dependabot.yml`), which together give the dependency list but not an SBOM document.

Proposed: generate a CycloneDX or SPDX SBOM for each release, attach it to the release, and attest it with the other artifacts (`docs/delivery/artifact-provenance.md`).
