# Production environment

Lifecycle status: current implementation

For Burner itself, production is the release channel: the marketplace branch and GitHub release assets, published by `.github/workflows/release.yml` after signing reviewers approve (`docs/delivery/cd-policy.md`).

For a project that uses Burner, gate G14 requires an `environment` record with `environment: production`, data class `production` and approved automated deployment. A production deployment is a mandatory-approval operation: the agent stages it with `burner_approval_stage` (category `production_deployment`), and a human executes it.
