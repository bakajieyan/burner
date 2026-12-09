# ADR-0001: MCP tool annotations, structured results and POSIX installer

Lifecycle status: approved architecture

## Status

Accepted for the repository-gap change.

## Context

The `burner-mcp` server returned every tool result as text only, and no tool declared MCP annotations. Clients cannot tell which tools are read-only, idempotent or open-world without them. The repository also had a PowerShell installer and no POSIX equivalent.

## Decision

1. Every tool definition declares `annotations` with `readOnlyHint`, `destructiveHint`, `idempotentHint` and `openWorldHint`. `burner_blob_get` counts as read-only. Only `burner_control_plane_sync` is open-world.
2. Object-valued successful results add `structuredContent` next to the text `content`. Error results keep their existing shape.
3. `scripts/install-local.sh` mirrors `scripts/install-local.ps1` for macOS and Linux.

## Consequences

- Clients can use annotations to decide when to ask for confirmation.
- Text clients still receive the JSON as text, so nothing breaks for them.
- Annotation accuracy is a maintenance duty. A new tool needs an entry in `annotations()`.
- The POSIX installer is not yet verified on a POSIX host (see `docs/product/risk-register.md`, RISK-002).

## Alternatives considered

- Text-only results with no annotations. Rejected because clients lose the read-only signal.
- Separate read and write servers. Rejected as more surface for the same gate logic.
