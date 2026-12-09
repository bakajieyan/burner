<!-- Title: a Conventional Commits header, e.g. `feat(mcp): add branch lint`. Every commit in this branch lands on main unchanged by fast-forward, so each one must be a Conventional Commit too. -->

## What and why

## Checks

- [ ] Branch follows Conventional Branch (`feature/`, `bugfix/`, `hotfix/`, `release/`, `chore/`, ...)
- [ ] Rebased onto `main`, conflicts fixed, no merge commits; lands by fast-forward, never squash
- [ ] `cargo fmt`, `cargo clippy -D warnings`, `cargo test` and `structure-check` pass
- [ ] Tests pin the new behavior; README or skills updated if agent-facing behavior changed
