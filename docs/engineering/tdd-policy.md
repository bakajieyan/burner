# TDD policy

Lifecycle status: current implementation

- Behavior changes come with tests that pin the new behavior (`CONTRIBUTING.md`).
- Tests run in CI (`cargo test --workspace` in the `check` job) and are recorded as a check for G3.
- Test-first ordering is not enforced by any tool. Reviewers check it.
- A change that adds behavior without a test is incomplete. Note any gap in `docs/quality/test-matrix.md` (Coverage gaps) and in the risk register.
