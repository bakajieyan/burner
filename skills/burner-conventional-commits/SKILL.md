---
name: burner-conventional-commits
description: Write commit messages and pull request titles per Conventional Commits and map them to Semantic Versioning. Use when committing, titling a pull request, preparing a release or fixing a failed conventional-commits check in /burner work.
---

# Conventional Commits

## Anatomy

```
<type>(<scope>)<!>: <summary>

<body: why the change was needed>

<footer: Closes #123, BREAKING CHANGE: ..., Co-authored-by: ...>
```

Only the header is required. The header says what changed, the body why, the footer carries metadata.

## Header rules

- Summary in the imperative: "add", "fix", "remove", never "added" or "adds". Test: "If applied, this commit will <summary>".
- About 50 characters, lowercase after the colon, no trailing period. Wrap the body at 72 columns.
- Scope is optional: one consistent kebab-case name per module, e.g. `feat(control-plane): ...`.

## Types

| Type | Use for | Version effect |
| --- | --- | --- |
| `feat` | New behavior for users | minor |
| `fix` | Bug fix | patch |
| `perf` | Faster, same behavior | patch |
| `refactor` | Restructure, same behavior | none |
| `docs`, `test`, `build`, `ci`, `style`, `chore` | Docs, tests, build, pipelines, formatting, housekeeping | none |
| `revert` | Revert an earlier commit | as reverted |

A breaking change adds `!` after the type or scope, or a `BREAKING CHANGE:` footer (uppercase), and bumps the major version. Before 1.0.0 it bumps the minor version.

## Procedure

1. One logical change per commit; split unrelated edits.
2. Choose the type by the effect on users, not by the files touched.
3. Every commit lands on `main` unchanged: `main` only fast-forwards, with no squash and no merge commits. Rewrite unclear commits with an interactive rebase before landing. The pull request title follows the same rules.
4. Run `burner_commit_lint` over the change's range; it records the `conventional-commits` G3 check. CI lints every commit in a pull request and its title with `burner-mcp lint --commit`.
5. Release Please derives the next version and the changelog from these headers; a wrong type means a wrong version.

| Good | Bad |
| --- | --- |
| `feat(search): add full-text endpoint` | `Added search` |
| `fix(auth)!: reject tokens issued before a password reset` | `fix: stuff.` |
| `chore(deps): bump serde to 1.0.200` | `update` |
