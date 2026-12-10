# Contributing to Burner

## Development

Requirements: Rust 1.88 or newer.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -q -p structure-check
```

All four must pass before a pull request is merged; CI runs them on Linux and Windows. `structure-check` enforces the limits in `AGENTS.md`: cyclomatic complexity at most 10 and control-flow nesting at most 1 per function, at most 50 lines per function and 300 lines per file.

## Layout

| Path | Contents |
| --- | --- |
| `crates/burner-core` | Lifecycle engine, storage, audit chain, docs validator |
| `crates/burner-mcp` | MCP stdio server and CLI |
| `crates/burner-control-plane` | Self-hosted control-plane HTTP server |
| `agents/`, `skills/`, `rules/`, `commands/`, `hooks/` | Plugin assets loaded by Grok Build |
| `definitions/models.json` | Sample model pins for the subagents |
| `evaluation/` | Fold-back evaluation for subagents |
| `tools/structure-check` | Structural-limit validator run in CI |
| `assets/readme/` | Rendered README art; edit it only by replacing the rendered files |
| `assets/fonts/` | Brand fonts under the SIL Open Font License |
| `scripts/install-local.ps1` | Builds and installs the plugin locally on Windows |
| `scripts/install-local.sh` | Builds and installs the plugin locally on macOS and Linux |

## Rules

- Behavior changes come with tests that pin the new behavior, and README or skill updates when agent-facing behavior changes.
- Gates only tighten. Do not add waivers, skip paths or treat `skipped`, `unavailable` or `not_run` as a pass.
- Mutating MCP tools return IDs and status, not the stored content.
- Do not commit binaries by hand. The release workflow builds and lays out `bin/`.

## Branches, commits and releases

- `main` is the only long-lived branch. Work on short-lived branches named per the `burner-conventional-branch` skill: `<type>/<description>` with `feature/`, `bugfix/`, `hotfix/`, `release/` or `chore/` (agent branches may use `ai/`, `claude/`, `cursor/`, ...), lowercase with hyphens.
- Commits and pull request titles follow the `burner-conventional-commits` skill: `<type>(<scope>): <imperative summary>`, `!` or a `BREAKING CHANGE:` footer for breaking changes. CI checks every commit in the pull request, the title and the branch with `burner-mcp lint`, the same rules as `burner_commit_lint`.
- `main` only moves by fast-forward. Never squash and never create merge commits. Rebase the branch onto `main` (`git fetch && git rebase origin/main`), fix conflicts, rerun the checks and force-push the branch with `--force-with-lease`. Once CI passes, land it with `git push origin <branch>:main`, which the remote accepts only as a fast-forward. CI rejects pull requests that contain merge commits.
- Releases are cut by Release Please: it keeps a release PR open with the next Semantic Version and the generated `CHANGELOG.md`. Fast-forwarding it into `main` tags the release; the release workflow then refuses to build unless CI passed on that exact commit, signs build provenance and publishes `release-manifest.json` tying the tag, commit, CI run and artifact digests together. Tags are never moved.

## License

By contributing you agree that your contributions are licensed under Apache-2.0.
