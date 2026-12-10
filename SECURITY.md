# Security policy

## Supported versions

Only the latest minor release receives security fixes.

## Reporting a vulnerability

Report vulnerabilities privately through GitHub Security Advisories ("Report a vulnerability" on the repository's Security tab). Do not open a public issue. Expect an acknowledgement within 3 business days and a fix or mitigation plan within 30 days for confirmed issues.

## Security model

- `burner-mcp` runs locally over stdio and makes no network calls unless `BURNER_CONTROL_PLANE_URL` is set.
- The control-plane client speaks plain HTTP only and refuses `https://` URLs. Run the control plane on loopback or behind a TLS-terminating reverse proxy on a trusted network.
- Policy bundles are signed with HMAC-SHA256. The verifying key (`BURNER_CP_PINNED_KEY`) is a shared secret: provide it through the process environment, never through `mcp.json`, plugin variables or the repository.
- Audit data sent to the control plane is metadata only (sequence, timestamp, event name, hashes). The server rejects payloads with other fields.
- Workspace file reads refuse paths outside the workspace, inside `.burner/`, and common secret files (`.env`, key and credential files). Audit summaries are scrubbed of PEM blocks, bearer and basic credentials, and token-style assignments.
- Mandatory-approval operations (production deployment, destructive database operations, irreversible deletion, financial transactions, credential or access changes, security-policy exceptions, external publication such as public releases or announcements — not pushing a development branch or opening a pull request) are never executed by the plugin. They are staged under `.burner/staged/` for a human to run.
