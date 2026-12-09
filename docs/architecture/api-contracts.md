# API contracts

Lifecycle status: current implementation

This document describes the two external contracts of Burner: the MCP tool surface served by `burner-mcp`, and the HTTP surface of the optional `burner-control-plane`.

## 1. MCP tool contract (`burner-mcp`, stdio JSON-RPC 2.0)

Sources: `crates/burner-mcp/src/rpc.rs`, `crates/burner-mcp/src/definitions.rs`, `crates/burner-mcp/src/shaping.rs`.

- Supported protocol versions: `2025-06-18`, `2025-03-26`, `2024-11-05`. An unknown request falls back to `2025-06-18`.
- Methods: `initialize`, `ping`, `tools/list`, `tools/call`, `resources/list` (empty), `prompts/list` (empty). Any other method returns error `-32601`.
- Tool definitions carry `name`, `description`, `annotations` (`readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`) and `inputSchema` with `additionalProperties: false`.
- Read tools accept `detail` (`summary` or `full`), `fields`, `limit` (1 to `MAX_LIMIT`) and `cursor`. `burner_blob_get` always runs with `detail: full`.
- A successful `tools/call` returns `content` (one text item containing the JSON) and, for JSON-object results, `structuredContent` with the same object. `isError` is `false`.
- A failed `tools/call` returns `content` with `{"error": "<message>"}` and `isError: true`. It has no `structuredContent`.
- Mutating tools return `{id, status}` or an equivalent persisted reference. They do not echo persisted bodies.

## 2. Control-plane HTTP contract (`burner-control-plane`)

Sources: `crates/burner-control-plane/src/routes.rs`, `crates/burner-control-plane/src/main.rs`.

| Method | Path | Handler |
| --- | --- | --- |
| GET | `/health` | `policy::health` |
| GET | `/v1/bundle` | `policy::get_bundle` (signed policy bundle, `?project=`) |
| PUT, POST | `/v1/policy` | `policy::publish` |
| POST | `/v1/killswitch` | `killswitch::set` |
| POST | `/v1/audit/ingest` | `audit::ingest` |
| GET | `/v1/audit/verify` | `audit::verify` |
| GET | `/v1/admin/log` | `admin_log::summary` |
| POST | `/v1/tracker/sync` | `tracker::sync` |

Configuration (environment variables read in `main.rs`):

- `BURNER_CP_ADDR`: bind address. Default `127.0.0.1:8787`.
- `BURNER_CP_DATA_DIR`: data directory. Default `cp-data`.
- `BURNER_CP_SIGNING_KEY`: optional signing key. Its absence is reported in the startup flags.
- `BURNER_CP_ADMIN_TOKEN`: optional admin token.
- `BURNER_CP_AUDITOR_TOKEN`: optional auditor token.

Failure behavior:

- A bind failure is logged as a `bind_failed` service event and the process exits with code 1 (`crates/burner-control-plane/src/main.rs`).
- The client side, `burner_control_plane_sync`, degrades safely when the service is unreachable. Cached kill switches remain in effect.

Open items (not confirmed in this document):

- The per-route authentication requirement (which token each route needs) is not stated here. It must be confirmed from `routes.rs` and handler code before the contract is approved.
- No TLS termination is defined in Burner itself. See `docs/product/risk-register.md`, RISK-004.
