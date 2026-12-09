# Acceptance criteria: close repository gaps and improve MCP tool calls

Lifecycle status: proposed future architecture

Each criterion maps to a requirement in `docs/product/requirements.md`. A criterion is met only when its verification method has produced a recorded `passed` check or artifact.

| ID | Criterion | Verifies | Verification method | Status |
| --- | --- | --- | --- | --- |
| AC-001 | `burner_docs_validate` reports `valid: true` for the whole required tree. | REQ-001 | Tool call, recorded as a check | Not yet run |
| AC-002 | `crates/burner-mcp/src/definitions.rs` attaches `annotations` to every tool, and `tools/list` returns them. | REQ-002 | Unit or integration test, or `tools/list` inspection | Code written, not yet tested |
| AC-003 | Object-valued results include `structuredContent`; `isError` results do not change shape. | REQ-003 | `cargo test --workspace` plus an MCP round trip | Code written, not yet tested |
| AC-004 | `scripts/install-local.sh` passes `sh -n` and installs on macOS or Linux. | REQ-004 | `sh -n` in CI, manual install on POSIX | `sh -n` not run; install not run |
| AC-005 | `.github/ISSUE_TEMPLATE/*.yml` parse as YAML, and `CODE_OF_CONDUCT.md` exists. | REQ-005 | YAML parse and file-existence check | Not yet run |
| AC-006 | `docker build` succeeds, and the container starts with the variables from `docker-compose.yml`. | REQ-006 | `docker build` and `docker compose up` on a host with Docker | Not run (no Docker on the host) |
| AC-007 | Rust fmt, clippy, workspace tests and structure-check pass. | NFR-001, NFR-002 | Commands recorded with `burner_check_record` | Passed in the background run; to be recorded |
| AC-008 | A scan finds no secrets or absolute local paths in the added files. | NFR-003 | Grep-based review, recorded as a check | Not yet run |
