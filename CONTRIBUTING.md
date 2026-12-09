# Contributing to Burner

## Development

Requirements: Rust 1.85 or newer.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -q -p structure-check
```

All four must pass before a pull request is merged; CI runs them on Linux, macOS and Windows. `structure-check` enforces the limits in `AGENTS.md`: cyclomatic complexity at most 10 and control-flow nesting at most 1 per function, at most 50 lines per function and 300 lines per file.

## Layout

| Path | Contents |
| --- | --- |
| `crates/burner-core` | Lifecycle engine, storage, audit chain, docs validator |
| `crates/burner-mcp` | MCP stdio server and CLI |
| `crates/burner-control-plane` | Self-hosted control-plane HTTP server |
| `agents/`, `skills/`, `rules/`, `commands/` | Plugin assets loaded by Grok Build |
| `definitions/models.json` | Sample model pins for the subagents |
| `evaluation/` | Fold-back evaluation for subagents |
| `tools/structure-check` | Structural-limit validator run in CI |
| `scripts/install-local.ps1` | Builds and installs the plugin locally on Windows |

## Rules

- Behavior changes come with tests that pin the new behavior, and README or skill updates when agent-facing behavior changes.
- Gates only tighten. Do not add waivers, skip paths or treat `skipped`, `unavailable` or `not_run` as a pass.
- Mutating MCP tools return IDs and status, not the stored content.
- Commit messages follow Conventional Commits (`feat:`, `fix:`, `docs:`, ...); `burner_commit_lint` uses the same rules.
- Do not commit binaries by hand. The release workflow builds and lays out `bin/`.

## License

By contributing you agree that your contributions are licensed under Apache-2.0.
