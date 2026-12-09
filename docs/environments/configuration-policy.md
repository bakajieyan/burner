# Configuration policy

Lifecycle status: current implementation

| Variable | Used by | Purpose | Secret |
| --- | --- | --- | --- |
| `BURNER_WORKSPACE` | `burner-mcp` | Workspace root | No |
| `BURNER_CONTROL_PLANE_URL` | `burner-mcp` | Enables control-plane sync (plain HTTP only) | No |
| `BURNER_CP_PINNED_KEY` | `burner-mcp` | Verifying key for signed bundles | Yes |
| `BURNER_CP_ADDR` | `burner-control-plane` | Bind address (default `127.0.0.1:8787`) | No |
| `BURNER_CP_DATA_DIR` | `burner-control-plane` | Data directory (default `cp-data`) | No |
| `BURNER_CP_SIGNING_KEY` | `burner-control-plane` | Bundle signing key | Yes |
| `BURNER_CP_ADMIN_TOKEN` | `burner-control-plane` | Admin token | Yes |
| `BURNER_CP_AUDITOR_TOKEN` | `burner-control-plane` | Auditor token | Yes |

Rules:

- Secrets come from the process environment, never from `mcp.json`, plugin variables or the repository (`SECURITY.md`).
- `docker-compose.yml` reads secrets from the host environment and fails if they are unset.
- Project policy can only tighten the default policy (`docs/architecture/architecture-principles.md`).
