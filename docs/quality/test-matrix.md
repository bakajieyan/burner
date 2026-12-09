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
| `burner-mcp` | `tests/protocol.rs` | 3 | passed | MCP tool annotations, `structuredContent`, parallel stdio burst, and stop-hook continuation |
| `burner-control-plane` | unit tests in `src/` | 3 | passed | Control-plane internals |
| `burner-control-plane` | `tests/e2e.rs` | 8 | passed | Control-plane end to end (including concurrent health checks) |
| `structure-check` | unit test in `src/main.rs` | 1 | passed | Structural limits |

## Coverage gaps for this change

| Requirement | Gap | Planned test |
| --- | --- | --- |
| REQ-004 (POSIX installer) | `scripts/install-local.sh` is not run and is not syntax-checked in CI. The CI `sh -n` step covers only `bin/burner-mcp`. | Add `sh -n scripts/install-local.sh` to `.github/workflows/ci.yml`, and run the installer on a POSIX host. |
| REQ-005 (issue templates) | No YAML parse check. | Add a YAML parse check. |
| REQ-006 (Docker) | No build. | `docker build` and `docker compose config`. |

## Summary

- Executed: 1 check (`chk-0001`), covering the Rust workspace.
- Not executed: every gap row above.
