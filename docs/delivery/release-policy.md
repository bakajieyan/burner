# Release policy

Lifecycle status: current implementation

Source: `.github/workflows/release.yml`, `release-please-config.json`.

A release is cut only when all of these hold:

- The tag was created by Release Please and points at the commit that was verified.
- The required CI jobs passed on that exact commit (`verify` job).
- `Cargo.toml` `version` equals the tag without `v`.
- `.cursor-plugin/plugin.json` contains the same version.
- `CHANGELOG.md` has a heading for the version.
- Every target builds and its tests pass with `--release --locked`.
- The release manifest (`release-manifest.json`) ties tag, commit, CI run and artifact digests together, and build provenance is attested.

Tags are never moved. A bad release is fixed by a new version.
