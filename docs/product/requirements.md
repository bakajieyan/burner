# Requirements: close repository gaps and improve MCP tool calls

Lifecycle status: proposed future architecture

Change: `chg-1796839530`. Scope is the gaps reported by `/burner whats missing in this repo` and the follow-up `fix it` request.

## Functional requirements

| ID | Requirement | Source |
| --- | --- | --- |
| REQ-001 | The required `docs/` tree (`crates/burner-core/src/docs.rs`, `REQUIRED_DOCS` and `REQUIRED_COLLECTIONS`) exists, and every document is non-stub and carries a `Lifecycle status:` line. | Gap report |
| REQ-002 | Every MCP tool definition declares `annotations` (`readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`) that match the tool's behavior. | MCP tool-call improvement |
| REQ-003 | Tool results that are JSON objects are returned as `structuredContent` in addition to the text `content`, and error results keep the existing shape. | MCP tool-call improvement |
| REQ-004 | A POSIX local installer (`scripts/install-local.sh`) mirrors `scripts/install-local.ps1` for macOS and Linux. | Gap report |
| REQ-005 | Repository hygiene files exist: GitHub issue forms (`.github/ISSUE_TEMPLATE/`), with blank issues disabled and a private security-advisory link, and `CODE_OF_CONDUCT.md`. | Gap report |
| REQ-006 | A container definition (`Dockerfile`, `docker-compose.yml`) runs `burner-control-plane` using the environment variables it reads (`BURNER_CP_ADDR`, `BURNER_CP_DATA_DIR`, `BURNER_CP_SIGNING_KEY`, `BURNER_CP_ADMIN_TOKEN`). Secrets come from the host environment and are never written into the file. | Gap report |

## Non-functional requirements

| ID | Requirement |
| --- | --- |
| NFR-001 | `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace` and `structure-check` pass on the Windows host. |
| NFR-002 | No source file or function exceeds the structural limits in `AGENTS.md`. |
| NFR-003 | No secrets, local absolute paths or private hosts are committed. |

## Out of scope

- Publishing a container image or changing release workflows.
- Changing gate logic, phase logic or the control-plane protocol.
