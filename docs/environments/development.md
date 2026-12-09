# Development environment (for projects that use Burner)

Lifecycle status: proposed future architecture

Burner does not run a development environment for itself. For a project that uses Burner, gate G9 requires a promotion record:

- Practice `environment`, kind `promotion`, with `environment: development`.
- Data class `synthetic`, deployment `automated`.
- The G8 immutable artifact digest, and a policy map with no drift.

The rules are in `crates/burner-core/src/environments.rs`. The environment's own infrastructure is not described here.
