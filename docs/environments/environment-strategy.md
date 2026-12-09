# Environment strategy

Lifecycle status: current implementation

Two sets of environments apply.

1. **Burner itself.** Burner runs on a developer machine (the `local` environment), and optionally as a self-hosted control plane in a container (`Dockerfile`, `docker-compose.yml`). Its releases go to the marketplace branch and GitHub release assets (`docs/delivery/cd-policy.md`).
2. **Projects that use Burner.** A change moves through the promotion gates G9 (development), G10 (integration), G11 (staging), G13 (canary) and G14 (production). Each promotion is recorded with an `environment` practice record (`docs/environments/configuration-policy.md`). The data class and deployment mode must follow the environment policy in `crates/burner-core/src/environments.rs`.

Each environment document in this folder says which of the two applies.
