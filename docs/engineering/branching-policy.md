# Branching policy

Lifecycle status: current implementation

Branch names follow the `burner-conventional-branch` skill: `<type>/<description>`, lowercase, with hyphens.

| Prefix | Use |
| --- | --- |
| `feature/` | New behavior |
| `bugfix/` | Fix to existing behavior |
| `hotfix/` | Urgent fix to a released version |
| `release/` | Release preparation |
| `chore/` | Maintenance with no behavior change |

Agent branches may use `ai/`, `claude/`, `cursor/` and similar prefixes.

CI checks the branch name with `burner-mcp lint --branch` (`conventions` job). Two generated branches are exempt: `dependabot/*` and `release-please--*`.
