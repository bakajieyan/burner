//! Workspace path policy: relative-path normalization and secret-file detection.

use std::path::{Component, Path};

/// Converts a path to a forward-slash workspace-relative form without `.`/`..` escapes.
/// Backslashes count as separators on every OS, so `..\x` cannot pass as a file name on Unix.
pub fn normalize_rel_path(rel: &str) -> Result<String, String> {
    let unified = rel.replace('\\', "/");
    let p = Path::new(&unified);
    if p.is_absolute() || unified.starts_with('/') {
        return Err(format!("{rel}: paths must be workspace-relative"));
    }
    let parts = p
        .components()
        .filter(|c| *c != Component::CurDir)
        .map(|c| match c {
            Component::Normal(s) => Ok(s.to_string_lossy().to_string()),
            _ => Err(format!("{rel}: path escapes the workspace")),
        })
        .collect::<Result<Vec<String>, String>>()?;
    if parts.is_empty() {
        return Err("empty path".into());
    }
    Ok(parts.join("/"))
}

pub fn validate_slug(slug: &str) -> Result<(), String> {
    if slug.is_empty() {
        return Err("change_id slug must not be empty".into());
    }
    let valid = slug
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if !valid {
        return Err(format!(
            "{slug}: change_id must be a single slug (ASCII letters, digits, '-' or '_')"
        ));
    }
    Ok(())
}

pub fn is_secret_path(normalized: &str) -> bool {
    let name = normalized
        .rsplit('/')
        .next()
        .unwrap_or(normalized)
        .to_ascii_lowercase();
    let example = [".example", ".sample", ".template", ".dist"]
        .iter()
        .any(|s| name.ends_with(s));
    (name.starts_with(".env") && !example)
        || [".pem", ".key", ".p12", ".pfx", ".jks", ".keystore"]
            .iter()
            .any(|s| name.ends_with(s))
        || ["id_rsa", "id_dsa", "id_ecdsa", "id_ed25519"]
            .iter()
            .any(|s| name.starts_with(s) && !name.ends_with(".pub"))
        || name == "credentials"
        || name.starts_with("credentials.")
        || name == ".npmrc"
        || name == ".pypirc"
        || name == ".netrc"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_rules() {
        assert_eq!(normalize_rel_path("./docs\\a.md").unwrap(), "docs/a.md");
        assert!(normalize_rel_path("../x").is_err());
        assert!(normalize_rel_path("..\\x").is_err());
        assert!(normalize_rel_path("docs\\..\\..\\x").is_err());
        assert!(normalize_rel_path("\\x").is_err());
        assert!(normalize_rel_path("/etc/passwd").is_err());
        assert!(normalize_rel_path("docs/../../x").is_err());
        assert!(normalize_rel_path("./.").is_err());
        assert!(is_secret_path(".env"));
        assert!(is_secret_path("config/.env.local"));
        assert!(!is_secret_path(".env.example"));
        assert!(is_secret_path("keys/server.pem"));
        assert!(!is_secret_path("keys/id_ed25519.pub"));
        assert!(!is_secret_path("docs/product/requirements.md"));
    }
}
