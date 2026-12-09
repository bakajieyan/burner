# G6 evidence: validation evidence

Lifecycle status: current implementation

Validation checks executed on branch `feature/repo-gap-closure`:

- Code structure limits (`AGENTS.md`: cyclomatic complexity <= 10, nesting <= 1, file <= 300 lines, function <= 50 lines): verified by `cargo run -p structure-check` in CI (`check (ubuntu-latest)` and `check (windows-latest)`, run `48407648541`) and locally (`chk-0003`).
- Formatting and lints: `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` passed in CI run `48407648541`.
- Documentation tree and lifecycle labels: `burner_docs_validate` reports `valid: true` across the required `docs/` tree.
- Conventional Commits and branch naming: `burner-mcp lint` passed in CI (`conventions`, run `48407648541`) and locally (`chk-0004`).
- POSIX installer syntax: `sh -n scripts/install-local.sh` passed (exit 0).
