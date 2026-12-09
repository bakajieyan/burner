# Security checklist

Lifecycle status: current implementation

Source: `SECURITY.md`. Status is as of the repository-gap change.

- [x] `burner-mcp` makes no network calls unless `BURNER_CONTROL_PLANE_URL` is set.
- [x] The control-plane client refuses `https://` URLs (plain HTTP only).
- [ ] Control-plane per-route authentication is confirmed against the handlers (`docs/architecture/api-contracts.md`, open items).
- [x] Compose publishes the control plane on `127.0.0.1` only (`RISK-004`).
- [x] Policy bundles are signed with HMAC-SHA256.
- [x] Audit ingest accepts metadata only.
- [x] Workspace reads refuse paths outside the workspace, inside `.burner/`, and secret files.
- [x] Audit summaries are scrubbed of credentials.
- [x] Mandatory-approval operations are staged, not executed.
- [ ] Container image built and run as a non-root user (`VP-006` not yet run).
- [ ] Secret and absolute-path scan of the repository (`VP-007` not yet run).
