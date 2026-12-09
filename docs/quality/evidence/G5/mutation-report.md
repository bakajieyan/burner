# G5 evidence: mutation report

Lifecycle status: current implementation

Tool: `cargo-mutants 27.1.0` (output written outside the repository via `-o $TEMP/...`; `.gitignore` also ignores `/mutants.out/` and `/mutants.out.old/`).

| Target | Command | Caught | Missed | Unviable |
| --- | --- | ---: | ---: | ---: |
| `crates/burner-mcp/src/definitions.rs` | `cargo mutants -p burner-mcp -f crates/burner-mcp/src/definitions.rs --timeout 30 --no-shuffle -- --test protocol` | 14 | 0 | 0 |
| `crates/burner-core/src/storage_lock.rs` | `cargo mutants -p burner-core -f crates/burner-core/src/storage_lock.rs --timeout 30 --no-shuffle` | 7 | 14 | 3 |

Details:
- `definitions.rs`: initial run missed `definitions.rs:14:9` (`||` -> `&&` in `annotations`). Fixed by asserting `idempotentHint` for `burner_docs_scaffold` (`true`) and `burner_assumption_record` (`false`) in `crates/burner-mcp/tests/protocol.rs` (14/14 caught).
- `storage_lock.rs`: initial run caught 0/21 viable mutants. Added unit tests in `crates/burner-core/src/storage_lock.rs` for `backoff_ms`, `StateLock` acquire/drop, and `rename_with_retry` (7/21 caught). Remaining 14 missed mutants are OS-contention (`PermissionDenied` / `AlreadyExists`) and 30-second stale-lock-age branches.

Scope limit: full-workspace mutation testing across `burner-control-plane` and the remaining files of `burner-core` and `burner-mcp` is tracked as a future practice in `docs/engineering/mutation-testing.md`.
