# Staging environment (for projects that use Burner)

Lifecycle status: proposed future architecture

Gate G11 requires a promotion record with `environment: staging`, data class `anonymized` and automated deployment. Burner does not provision or run this environment for itself. Rules are in `crates/burner-core/src/environments.rs`.
