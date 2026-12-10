use std::path::Path;
use std::process::Command;

pub const NO_GIT: &str = "no-git";

fn git(root: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).to_string())
}

pub fn head(root: &Path) -> String {
    git(root, &["rev-parse", "HEAD"])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| NO_GIT.to_string())
}

/// Files changed in the working tree plus commits since `base`. `None` when git is unavailable.
pub fn changed_files(root: &Path, base: &str) -> Option<Vec<String>> {
    let status = git(root, &["status", "--porcelain=v1", "-uall"])?;
    let mut files: Vec<String> = status
        .lines()
        .filter(|l| l.len() > 3)
        .map(|l| {
            let path = &l[3..];
            path.rsplit(" -> ")
                .next()
                .unwrap_or(path)
                .trim_matches('"')
                .to_string()
        })
        .collect();
    files.extend(committed_since(root, base));
    let mut files: Vec<String> = files
        .into_iter()
        .map(|f| f.replace('\\', "/"))
        .filter(|f| !f.is_empty() && !f.starts_with(".burner/"))
        .collect();
    files.sort();
    files.dedup();
    Some(files)
}

fn committed_since(root: &Path, base: &str) -> Vec<String> {
    if base == NO_GIT {
        return Vec::new();
    }
    git(root, &["diff", "--name-only", base, "HEAD"])
        .map(|diff| diff.lines().map(str::to_string).collect())
        .unwrap_or_default()
}

/// The checked-out branch name, or `None` on a detached HEAD or without git.
pub fn current_branch(root: &Path) -> Option<String> {
    git(root, &["rev-parse", "--abbrev-ref", "HEAD"])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s != "HEAD")
}

pub fn commit_subjects(root: &Path, range: &str) -> Option<Vec<String>> {
    git(root, &["log", "--format=%s", range]).map(|s| s.lines().map(str::to_string).collect())
}

/// `owned` entries are files or directory prefixes; `**`/`*` suffixes are treated as prefixes.
pub fn path_is_owned(path: &str, owned: &[String]) -> bool {
    owned.iter().any(|o| {
        let o = o.replace('\\', "/");
        let prefix = o
            .trim_end_matches("**")
            .trim_end_matches('*')
            .trim_end_matches('/');
        prefix.is_empty() || path == prefix || path.starts_with(&format!("{prefix}/"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ownership() {
        let owned = vec!["src/**".to_string(), "README.md".to_string()];
        assert!(path_is_owned("src/a/b.rs", &owned));
        assert!(path_is_owned("README.md", &owned));
        assert!(!path_is_owned("srcx/a.rs", &owned));
        assert!(!path_is_owned("docs/a.md", &owned));
    }
}
