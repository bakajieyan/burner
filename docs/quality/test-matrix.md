# Test matrix

Lifecycle status: current implementation

Source: `cargo test --workspace` run on the Windows host on 2026-12-10. The command and result are recorded in check `chk-0001`. Test counts come from that run. The "Suite area" column is inferred from file and module names only; each test's content has not been reviewed here.

| Crate or suite | Test file or module | Tests | Result | Suite area (inferred from name) |
| --- | --- | --- | --- | --- |
| `burner-core` | unit tests in `src/` | 31 | passed | Core engine and model |
| `burner-mcp` | `tests/check_integrity.rs` | 1 | passed | Check integrity |
| `burner-mcp` | `tests/conventions.rs` | 1 | passed | Conventional Commits and branch lint |
| `burner-mcp` | `tests/delegation.rs` | 1 | passed | Worker contracts and receipts |
| `burner-mcp` | `tests/environments.rs` | 1 | passed | Environment gates |
| `burner-mcp` | `tests/phases.rs` | 2 | passed | Phase transitions |
| `burner-mcp` | `tests/practices.rs` | 1 | passed | Practice records |
| `burner-control-plane` | unit tests in `src/` | 3 | passed | Control-plane internals |
| `burner-control-plane` | `tests/e2e.rs` | 7 | passed | Control-plane end to end |
| `structure-check` | unit test in `src/main.rs` | 1 | passed | Structural limits |

## Coverage gaps for this change

| Requirement | Gap | Planned test |
| --- | --- | --- |
| REQ-002 (MCP annotations) | No test reads `tools/list` and checks `annotations`. | Add an MCP round-trip test in `crates/burner-mcp/tests/`. |
| REQ-003 (`structuredContent`) | No test checks `structuredContent` on a successful `tools/call`, or its absence on errors. | Add the same MCP round-trip test. |
| REQ-004 (POSIX installer) | `scripts/install-local.sh` is not run and is not syntax-checked in CI. The CI `sh -n` step covers only `bin/burner-mcp`. | Add `sh -n scripts/install-local.sh` to `.github/workflows/ci.yml`, and run the installer on a POSIX host. |
| REQ-005 (issue templates) | No YAML parse check. | Add a YAML parse check. |
| REQ-006 (Docker) | No build. | `docker build` and `docker compose config`. |

## Summary

- Executed: 1 check (`chk-0001`), covering the Rust workspace.
- Not executed: every gap row above.
