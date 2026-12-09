# Dependency management

Lifecycle status: current implementation

- `Cargo.lock` is committed. Release builds use `--locked`.
- Dependabot is configured in `.github/dependabot.yml`. Dependabot branches (`dependabot/*`) are exempt from the branch-name check only.
- Each dependency update is a pull request that follows the normal conventions and CI.
- Rust toolchain: 1.85 or newer (`CONTRIBUTING.md`).
- Known gap: no SBOM is produced (`docs/delivery/sbom-policy.md`).
