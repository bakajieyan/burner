# CI policy

Lifecycle status: current implementation

Source: `.github/workflows/ci.yml`.

Triggers: push to `main`, and every pull request.

Job `check`, matrix over `ubuntu-latest`, `macos-latest` and `windows-latest`:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `cargo run -q -p structure-check`
- `sh -n bin/burner-mcp` on non-Windows runners

Job `conventions`, pull requests only: the branch must be based on the pull request's base commit (rebased, not merged), it must contain no merge commits, every commit and the title must pass `burner-mcp lint --commit`, and the branch name must pass `burner-mcp lint --branch` (except `dependabot/*` and `release-please--*`).

Required status checks for `main` are kept in sync with `release.yml` (`check (ubuntu-latest)`, `check (windows-latest)`, `conventions`). The ruleset itself is not stored in this repository.
