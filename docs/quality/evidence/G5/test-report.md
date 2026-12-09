# G5 evidence: test report

Lifecycle status: current implementation

Command: `cargo test --workspace` on branch `feature/repo-gap-closure` at head `9420428`.

Toolchain used locally: cargo and rustc 1.100.1. The pinned minimum is Rust 1.88 (`rust-version` in `Cargo.toml`); 1.88 has not been run locally yet.

| Test target | Tests | Result |
| --- | ---: | --- |
| burner-control-plane unit tests | 3 | pass |
| burner-control-plane `tests/e2e.rs` | 8 | pass |
| burner-core unit tests | 31 | pass |
| burner-mcp `tests/check_integrity.rs` | 1 | pass |
| burner-mcp `tests/conventions.rs` | 1 | pass |
| burner-mcp `tests/delegation.rs` | 1 | pass |
| burner-mcp `tests/environments.rs` | 1 | pass |
| burner-mcp `tests/phases.rs` | 2 | pass |
| burner-mcp `tests/practices.rs` | 1 | pass |
| burner-mcp `tests/protocol.rs` | 3 | pass |
| structure-check unit tests | 1 | pass |

Total: 53 tests, 0 failed, 0 ignored.

Scope note: there is no containerized integration suite yet. The MCP integration tests in `crates/burner-mcp/tests/` run in-process, and `crates/burner-control-plane/tests/e2e.rs` starts a local HTTP server. `docs/engineering/testing-strategy.md` lists the gaps.
