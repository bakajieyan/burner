# System architecture

Lifecycle status: current implementation

## Components

| Component | Path | Role |
| --- | --- | --- |
| `burner-core` | `crates/burner-core` | Library: lifecycle engine, gates, storage, audit chain, docs validator, JSON Schema subset. |
| `burner-mcp` | `crates/burner-mcp` | stdio MCP server and CLI. Exposes `burner_*` tools; shapes responses. |
| `burner-control-plane` | `crates/burner-control-plane` | Optional HTTP server (bounded worker pool): signed policy bundles, kill switches, audit ingestion, tracker sync. |
| Plugin assets | `agents/`, `skills/`, `rules/`, `commands/`, `hooks/`, `definitions/`, `evaluation/`, `mcp.json` | Loaded by Grok Build. `hooks/hooks.json` registers the `stop` hook that runs `bin/burner-mcp hook stop` to continue an active change. |
| `structure-check` | `tools/structure-check` | Enforces the structural limits in CI. |

## Data flow

1. An agent calls a `burner_*` tool over stdio.
2. `burner-mcp` dispatches the call to `burner-core`, which reads and writes `.burner/state.json` under the workspace.
3. Each mutation appends a hash-chained audit entry.
4. Optionally, `burner_control_plane_sync` fetches the signed policy bundle and kill switches over plain HTTP, and flushes audit metadata and the tracker outbox. If the service is unreachable, cached state stays in effect.

## Boundaries

- The control-plane client refuses `https://` URLs and speaks plain HTTP only (SECURITY.md). Use loopback or a TLS-terminating proxy.
- Mandatory-approval operations are staged under `.burner/staged/` and executed by a human.
- Workspace reads refuse paths outside the workspace, inside `.burner/`, and secret files (SECURITY.md). Registered artifacts therefore live in the repository (for example under `docs/`) so they are versioned, reviewable, and independently re-hashed at gate evaluation, while `.burner/` holds only runtime state, digests, blobs, and staged approval manifests.
