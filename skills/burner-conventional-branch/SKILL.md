---
name: burner-conventional-branch
description: Name Git branches per Conventional Branch (feature/, bugfix/, hotfix/, release/, chore/ and agent prefixes such as claude/ or cursor/). Use when creating, naming or checking a branch in /burner work, or when burner_commit_lint reports a nonconforming branch.
---

# Conventional Branch

## Format

`<type>/<description>`. Trunk branches (`main`, `master`, `develop`) take no prefix; never create a branch with a trunk name.

| Type | Alias | Use for |
| --- | --- | --- |
| `feature/` | `feat/` | New features or enhancements |
| `bugfix/` | `fix/` | Bug fixes |
| `hotfix/` | | Urgent production fixes |
| `release/` | | Release preparation, e.g. `release/v1.2.0` |
| `chore/` | | Dependencies, docs, configuration |
| `ai/`, `claude/`, `cursor/`, `copilot/`, `codex/` | | Branches an AI agent creates; prefer the vendor prefix, `ai/` when unknown |

## Rules

- Lowercase letters, digits, hyphens and dots only. No spaces, underscores or other symbols.
- No `--`, `..`, `-.` or `.-`, and no leading or trailing hyphen or dot in the description.
- Kebab-case, two to five words, about 50 characters in total. Put a ticket number in the description: `feature/issue-123-add-oauth`.
- Match the branch type to the commit types it will carry: `feature/*` with `feat:`, `bugfix/*` with `fix:`, `chore/*` with `chore:`.

| Valid | Invalid | Why |
| --- | --- | --- |
| `feature/add-login-page` | `Feature/Add-Login` | Uppercase |
| `fix/header-overflow` | `feature/new--login` | Doubled hyphen |
| `release/v1.2.0` | `release/v1.-2.0` | Hyphen next to a dot |
| `claude/refactor-auth-flow` | `fix/header_bug` | Underscore |
| `chore/upgrade-node-v20.11` | `unknown/some-task` | Unknown type |

## Procedure

1. Pick the type from the intent of the work; default to `feature/`.
2. Assemble the name and fix it: lowercase, replace spaces and underscores with hyphens, collapse doubled separators, strip leading and trailing ones.
3. Branch from the trunk the repository uses (the remote default branch, else `main`), after syncing it.
4. Keep the branch short-lived. Before landing, rebase it onto the trunk (`git fetch && git rebase origin/main`), fix conflicts, rerun the checks and push with `--force-with-lease`. Land it by fast-forward only (`git push origin <branch>:main`): never squash, never create a merge commit.
5. Validate with `burner_commit_lint` (it records the `conventional-branch` G3 check) or `burner-mcp lint --branch <name>` in CI. Bot branches such as Dependabot's are exempt in CI only.
