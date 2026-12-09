# CD policy

Lifecycle status: current implementation

Burner has no hosted environment that it deploys to. Continuous delivery means the release workflow (`.github/workflows/release.yml`) publishes artifacts for a tag that Release Please created:

1. The tag must point at a commit whose required CI jobs passed.
2. Binaries are built for eight targets (Windows, macOS, Linux, glibc and musl, x64 and arm64).
3. Windows binaries are signed in the `release-signing` environment, which has required reviewers. macOS and Linux binaries are not signed (`docs/delivery/artifact-signing.md`).
4. The plugin binaries are committed to the `marketplace` branch by fast-forward, and assets are attached to the GitHub release.

Deployment to customer environments is out of scope. See `docs/environments/environment-strategy.md`.
