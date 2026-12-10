use std::time::{SystemTime, UNIX_EPOCH};

pub fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn now_rfc3339() -> String {
    rfc3339(unix_now())
}

pub fn rfc3339(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// Accepts `YYYY-MM-DD`, `YYYY-MM-DDTHH:MM:SS[.fff](Z|+HH:MM|-HH:MM)`.
pub fn parse_rfc3339(s: &str) -> Option<i64> {
    let s = s.trim();
    let days = parse_date_days(s)?;
    if s.len() == 10 {
        return Some(days * 86_400);
    }
    let seconds = parse_time_seconds(s)?;
    let offset = parse_utc_offset(skip_fraction(&s[19..]))?;
    Some(days * 86_400 + seconds - offset)
}

fn parse_date_days(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    let y: i64 = s.get(0..4)?.parse().ok()?;
    let m: u32 = s.get(5..7)?.parse().ok()?;
    let d: u32 = s.get(8..10)?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some(days_from_civil(y, m, d))
}

fn parse_time_seconds(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 19 || !matches!(b[10], b'T' | b't' | b' ') {
        return None;
    }
    let hh: i64 = s.get(11..13)?.parse().ok()?;
    let mm: i64 = s.get(14..16)?.parse().ok()?;
    let ss: i64 = s.get(17..19)?.parse().ok()?;
    Some(hh * 3600 + mm * 60 + ss)
}

fn skip_fraction(rest: &str) -> &str {
    let Some(stripped) = rest.strip_prefix('.') else {
        return rest;
    };
    stripped.trim_start_matches(|c: char| c.is_ascii_digit())
}

fn parse_utc_offset(tz: &str) -> Option<i64> {
    if matches!(tz, "" | "Z" | "z") {
        return Some(0);
    }
    let sign = match tz.as_bytes().first() {
        Some(b'+') => 1,
        Some(b'-') => -1,
        _ => return None,
    };
    if tz.len() != 6 {
        return None;
    }
    let oh: i64 = tz.get(1..3)?.parse().ok()?;
    let om: i64 = tz.get(4..6)?.parse().ok()?;
    Some(sign * (oh * 3600 + om * 60))
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let mp = if m > 2 { m - 3 } else { m + 9 } as u64;
    let doy = (153 * mp + 2) / 5 + d as u64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        for secs in [0, 951_782_400, 1_796_774_400, 4_102_444_799] {
            assert_eq!(parse_rfc3339(&rfc3339(secs)), Some(secs));
        }
        assert_eq!(rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(
            parse_rfc3339("2026-12-09"),
            parse_rfc3339("2026-12-09T00:00:00Z")
        );
        assert_eq!(
            parse_rfc3339("2026-12-09T02:00:00+02:00"),
            parse_rfc3339("2026-12-09T00:00:00Z")
        );
        assert_eq!(parse_rfc3339("unix:123"), None);
    }

    #[test]
    fn parses_fractions_offsets_and_rejects_malformed() {
        let utc = parse_rfc3339("2026-12-09T00:00:00Z");
        assert_eq!(parse_rfc3339(" 2026-12-09t00:00:00.123z "), utc);
        assert_eq!(parse_rfc3339("2026-12-08 22:30:00.5-01:30"), utc);
        assert_eq!(parse_rfc3339("2026-12-09T00:00:00"), utc);
        assert_eq!(parse_rfc3339("2026-12-09T00:00:00+0200"), None);
        assert_eq!(parse_rfc3339("2026-12-09T00:00:00Q"), None);
        assert_eq!(parse_rfc3339("2026-12-09X00:00:00Z"), None);
        assert_eq!(parse_rfc3339("2026-13-09"), None);
        assert_eq!(parse_rfc3339("2026-12-09T00:00"), None);
    }
}
