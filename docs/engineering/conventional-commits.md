# Conventional Commits

Lifecycle status: current implementation

Every commit and the pull request title use:

```
<type>(<scope>): <imperative summary>
```

- A breaking change adds `!` after the type or scope, or a `BREAKING CHANGE:` footer.
- Types drive Semantic Versioning and the generated changelog (see `docs/delivery/versioning.md`).
- CI checks every commit in a pull request and the title with `burner-mcp lint --commit` (`conventions` job). The same rules back the `burner_commit_lint` tool.
- `docs/engineering/branching-policy.md` covers branch names.
