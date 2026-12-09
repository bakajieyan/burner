# Security model

Lifecycle status: current implementation

Source of record for the policy statements: `SECURITY.md`. This document restates them and names the code that enforces them.

## Trust boundaries

- **Local plugin (`burner-mcp`).** Runs over stdio. Makes no network calls unless `BURNER_CONTROL_PLANE_URL` is set.
- **Control plane (`burner-control-plane`).** Plain HTTP only. Run it on loopback or behind a TLS-terminating reverse proxy on a trusted network.
- **Tracker content.** Untrusted data. It never authorizes, approves or passes a gate.
- **Subagent receipts.** Checked against the contract's owned paths and against what git observed.

## Controls

| Control | Enforced by |
| --- | --- |
| Policy bundles are signed with HMAC-SHA256. The verifying key is a shared secret passed as `BURNER_CP_PINNED_KEY` in the process environment, never in `mcp.json`, plugin variables or the repository. | Control-plane signing and client verification |
| Audit data sent to the control plane is metadata only (sequence, timestamp, event name, hashes). The server rejects other fields. | Control-plane audit ingest |
| Workspace file reads refuse paths outside the workspace, inside `.burner/`, and common secret files (`.env`, key and credential files). | Storage layer (`crates/burner-core/src/storage.rs`) |
| Audit summaries are scrubbed of PEM blocks, bearer and basic credentials, and token-style assignments. | Audit layer (`crates/burner-core/src/audit.rs`) |
| Mandatory-approval operations are staged, never executed by the plugin. | `engine/approvals.rs` |

## Reporting

Vulnerabilities are reported privately through GitHub Security Advisories, as stated in `SECURITY.md`. Only the latest minor release receives security fixes.

## Open items

- The control-plane per-route authentication requirement is not confirmed in this document (see `docs/architecture/api-contracts.md`).
- Container packaging runs the control plane without TLS. The compose file publishes it on loopback only (RISK-004).
