# Pull request policy

Lifecycle status: current implementation

- Use `.github/pull_request_template.md`. Complete "What and why", "Verification evidence", "Breaking changes / migration notes" and the checklist.
- The title is a Conventional Commit header (`docs/engineering/conventional-commits.md`).
- Every commit in the pull request must be a Conventional Commit.
- The branch is rebased onto `main` with no merge commits, and lands by fast-forward. Squash is not used.
- Required CI checks: `check (ubuntu-latest)`, `check (windows-latest)` and `conventions` (`docs/delivery/ci-policy.md`).
- Mandatory-approval operations are staged for a human, not executed from the pull request (`SECURITY.md`).
