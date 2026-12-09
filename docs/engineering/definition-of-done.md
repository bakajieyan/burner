# Definition of done

Lifecycle status: current implementation

A change is done when all of these hold:

1. `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` and `cargo run -q -p structure-check` pass (`CONTRIBUTING.md`).
2. The behavior change has tests that pin it (`docs/engineering/tdd-policy.md`).
3. Agent-facing behavior changes are reflected in README, `docs/` or skills.
4. Docs under `docs/` carry a `Lifecycle status:` line and no stub marker (`burner_docs_validate`).
5. Commits, branch and title follow the conventions (`docs/engineering/conventional-commits.md`, `docs/engineering/branching-policy.md`).
6. The pull request is rebased onto `main` with no merge commits and has been reviewed (`docs/engineering/code-review-policy.md`).
7. Burner gates G0 to the current phase have passed with recorded evidence.
