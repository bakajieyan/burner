# Verification plan

Lifecycle status: proposed future architecture

This plan lists how each requirement in `docs/product/requirements.md` is verified. A row is complete only when its check is recorded as `passed`. Coverage gaps are listed in `docs/quality/test-matrix.md`.

| Step | Verifies | Method | Command or tool | Expected result | Status |
| --- | --- | --- | --- | --- | --- |
| VP-001 | NFR-001, NFR-002 | Local Rust validation | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo run -q -p structure-check` | All exit 0 | Passed (`chk-0001`) |
| VP-002 | REQ-001 | Docs tree validation | `burner_docs_validate` | `valid: true` | Pending. Classifier rejected earlier attempts. |
| VP-003 | REQ-002, REQ-003 | MCP round trip: `tools/list` shows annotations; `tools/call` returns `structuredContent` on success and not on error | New test in `crates/burner-mcp/tests/` | Test passes | Pending. Test not written. |
| VP-004 | REQ-004 | Shell syntax check, then POSIX install | `sh -n scripts/install-local.sh`; install on macOS or Linux | Syntax clean; `burner-mcp --version` runs | Pending. |
| VP-005 | REQ-005 | YAML parse of issue forms; existence of `CODE_OF_CONDUCT.md` | YAML parser over `.github/ISSUE_TEMPLATE/*.yml` | Parses | Pending. |
| VP-006 | REQ-006 | Container build and compose config | `docker build .`; `docker compose config` | Builds; config resolves with variables set | Pending. Docker not available on host. |
| VP-007 | NFR-003 | Secret and path scan of added files | Search for absolute local paths and secret-like strings in added files | No matches | Pending. |
| VP-008 | Schema of `burner_next` output | JSON Schema validation of a canonical example | `burner_json_validate` with `docs/architecture/schemas/next-step.schema.json` and `docs/architecture/schemas/examples/next-step.example.json`, gate G2 | `passed` | Pending. Run in this phase. |

## Entry and exit

- Entry: Phase 3 gate G2 requires the six specification artifacts.
- Exit: every step in the table is `passed`, or its gap is recorded in `docs/product/risk-register.md`.
