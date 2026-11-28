//! Calendar days as integers (days since 1970-01-01) and YYYY-MM-DD strings.

use std::time::{SystemTime, UNIX_EPOCH};

fn since_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

// shortcut: days are counted in UTC, so "tomorrow" starts at UTC midnight; switch to local time if pilot learners report odd review timing.
pub fn today() -> i64 {
    i64::try_from(since_epoch() / 86_400).unwrap_or(0)
}

pub fn now_secs() -> u64 {
    since_epoch()
}

/// Days since epoch to YYYY-MM-DD (Howard Hinnant's civil-from-days).
pub fn fmt(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// YYYY-MM-DD to days since epoch.
pub fn parse(s: &str) -> Option<i64> {
    let mut it = s.split('-');
    let y: i64 = it.next()?.parse().ok()?;
    let m: i64 = it.next()?.parse().ok()?;
    let d: i64 = it.next()?.parse().ok()?;
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_dates() {
        assert_eq!(fmt(0), "1970-01-01");
        assert_eq!(parse("2000-03-01"), Some(11_017));
        assert_eq!(fmt(11_017), "2000-03-01");
    }

    #[test]
    fn round_trip() {
        for d in [-1000, 0, 59, 60, 11_016, 20_784, 40_000] {
            assert_eq!(parse(&fmt(d)), Some(d));
        }
    }
}
