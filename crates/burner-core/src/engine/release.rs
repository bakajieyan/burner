use super::{effective_policy, BurnerEngine, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Semver(u64, u64, u64, bool);

pub fn parse_semver(v: &str) -> Option<Semver> {
    let v = v.trim().trim_start_matches('v');
    let core = v.split('+').next()?;
    let (core, pre) = match core.split_once('-') {
        Some((c, p)) if !p.is_empty() => (c, true),
        Some(_) => return None,
        None => (core, false),
    };
    let mut parts = core.split('.');
    let parse = |s: Option<&str>| -> Option<u64> {
        let s = s?;
        if s.is_empty() || (s.len() > 1 && s.starts_with('0')) {
            return None;
        }
        s.parse().ok()
    };
    let out = Semver(
        parse(parts.next())?,
        parse(parts.next())?,
        parse(parts.next())?,
        !pre,
    );
    parts.next().is_none().then_some(out)
}

impl BurnerEngine {
    pub fn set_release_version(&self, version: &str) -> Result<()> {
        let v = parse_semver(version)
            .ok_or_else(|| format!("{version} is not a Semantic Version (MAJOR.MINOR.PATCH)"))?;
        let state = self.state()?;
        let below_minimum = effective_policy(&state)
            .min_safe_version
            .as_deref()
            .and_then(parse_semver)
            .is_some_and(|min| v < min);
        if below_minimum {
            return Err(format!("{version} is below the minimum safe version"));
        }
        self.mutate("release_version_set", |s, _| {
            s.release_version = Some(version.trim().trim_start_matches('v').to_string());
            Ok(((), format!("Release version {version}")))
        })
    }
}
