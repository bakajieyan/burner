# Versioning

Lifecycle status: current implementation

- Versions follow Semantic Versioning.
- Release Please computes the next version from Conventional Commits (`docs/engineering/conventional-commits.md`) and keeps `.release-please-manifest.json` in step.
- The workspace version is in `Cargo.toml`, and the plugin version is in `.cursor-plugin/plugin.json`. The release workflow refuses to publish if they differ from the tag.
- A breaking change bumps the major version. A new feature bumps the minor version. A fix bumps the patch version.
- Burner's own change release version is set per change with `burner_release_set`.
