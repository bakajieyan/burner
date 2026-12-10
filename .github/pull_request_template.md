<!-- Title: a Conventional Commits header, e.g. `feat(mcp): add branch lint`. Every commit in this branch lands on main unchanged by fast-forward, so each one must be a Conventional Commit too. -->

## What and why

- **Change / Issue:** <!-- e.g. Closes #123 or Burner change_id -->
- **Summary:** <!-- Concise description of what changed and why -->

## Verification evidence

<!-- Commands run, test suites executed, or Burner check IDs -->

## Breaking changes / migration notes

<!-- None, or describe breaking changes and required migration steps -->

## Checks

- [ ] Branch follows Conventional Branch (`feature/`, `bugfix/`, `hotfix/`, `release/`, `chore/`, ...)
- [ ] Rebased onto `main`, conflicts fixed, no merge commits; lands by fast-forward, never squash
- [ ] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo run -q -p structure-check` pass
- [ ] Tests pin the new behavior; README, `docs/`, or skills updated if agent-facing behavior changed
- [ ] No secrets, private paths, or hand-committed binaries in the diff
- [ ] Mandatory-approval operations (if any) are staged, not executed directly
