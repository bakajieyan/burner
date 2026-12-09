# Trunk-based development

Lifecycle status: current implementation

- `main` is the only long-lived branch.
- Work happens on short-lived branches named per `docs/engineering/branching-policy.md`.
- `main` moves only by fast-forward. Squash merges and merge commits are not used.
- Branches are rebased onto `main`, the checks in `CONTRIBUTING.md` are rerun, and the branch is pushed with `--force-with-lease`.
- CI rejects a pull request that contains a merge commit (`conventions` job in `.github/workflows/ci.yml`).
- Release tags are never moved (`docs/delivery/release-policy.md`).
