//! Git naming conventions: Conventional Commits 1.0 headers
//! and Conventional Branch names, as described by the `burner-conventional-commits`
//! and `burner-conventional-branch` skills.

const COMMIT_TYPES: &[&str] = &[
    "feat", "fix", "docs", "style", "refactor", "perf", "test", "build", "ci", "chore", "revert",
];

/// Purpose prefixes with their aliases, then the AI agent source prefixes.
const BRANCH_TYPES: &[&str] = &[
    "feature", "feat", "bugfix", "fix", "hotfix", "release", "chore", "ai", "copilot", "cursor",
    "claude", "codex",
];

const TRUNK_BRANCHES: &[&str] = &["main", "master", "develop"];

/// Conventional Commits 1.0 header check: `<type>[(scope)][!]: <description>`.
pub fn is_conventional_commit(subject: &str) -> bool {
    let Some((head, desc)) = subject.split_once(": ") else {
        return false;
    };
    if desc.trim().is_empty() {
        return false;
    }
    let head = head.strip_suffix('!').unwrap_or(head);
    let ty = match head.split_once('(') {
        Some((ty, scope)) if scope.ends_with(')') && scope.len() >= 2 => ty,
        Some(_) => return false,
        None => head,
    };
    COMMIT_TYPES.contains(&ty)
}

/// Conventional Branch check: a trunk branch, or `<type>/<description>` where the
/// description is lowercase alphanumerics, hyphens and dots, with no doubled, adjacent,
/// leading or trailing separators.
pub fn is_conventional_branch(name: &str) -> bool {
    if TRUNK_BRANCHES.contains(&name) {
        return true;
    }
    let Some((ty, desc)) = name.split_once('/') else {
        return false;
    };
    BRANCH_TYPES.contains(&ty) && is_branch_description(desc)
}

fn is_branch_description(desc: &str) -> bool {
    let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '.';
    let separator = |c: char| c == '-' || c == '.';
    let doubled = ["--", "..", "-.", ".-"].iter().any(|p| desc.contains(p));
    !desc.is_empty()
        && desc.chars().all(allowed)
        && !desc.starts_with(separator)
        && !desc.ends_with(separator)
        && !doubled
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commit_headers() {
        assert!(is_conventional_commit("feat: add login"));
        assert!(is_conventional_commit("fix(auth)!: reject stale tokens"));
        assert!(!is_conventional_commit("Add login"));
        assert!(!is_conventional_commit("feat(: broken"));
        assert!(!is_conventional_commit("unknown: thing"));
    }

    #[test]
    fn branch_names_from_the_specification() {
        let valid = [
            "main",
            "develop",
            "feature/add-login-page",
            "feat/add-login-page",
            "fix/header-bug",
            "hotfix/security-patch",
            "release/v1.2.0",
            "chore/upgrade-node-v20.11",
            "feature/issue-123-new-login",
            "cursor/fix-header-bug",
            "claude/security-patch",
        ];
        let invalid = [
            "Feature/Add-Login",
            "feature/new--login",
            "feature/-new-login",
            "feature/new-login-",
            "release/v1.-2.0",
            "fix/header bug",
            "fix/header_bug",
            "unknown/some-task",
            "feature/",
            "trunk",
        ];
        valid
            .iter()
            .for_each(|b| assert!(is_conventional_branch(b), "{b}"));
        invalid
            .iter()
            .for_each(|b| assert!(!is_conventional_branch(b), "{b}"));
    }
}
