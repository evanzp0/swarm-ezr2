use std::time::{SystemTime, UNIX_EPOCH};

#[must_use]
pub fn fmt_created(unix: u64) -> String {
    const CST: i64 = 8 * 3600;
    let t = unix as i64 + CST;
    let days = t.div_euclid(86_400);
    let secs = t.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}",
        secs / 3600,
        (secs % 3600) / 60
    )
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[must_use]
pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::{fmt_created, unix_now};

    #[test]
    fn epoch_anchor() {
        assert_eq!(fmt_created(0), "1970-01-01 08:00");
    }

    #[test]
    fn march_anchor() {
        assert_eq!(fmt_created(5_097_600), "1970-03-01 08:00");
    }

    #[test]
    fn february_anchor_kills_mp_div() {
        assert_eq!(fmt_created(2_678_400), "1970-02-01 08:00");
    }

    #[test]
    fn leap_era_tail_anchor() {
        assert_eq!(fmt_created(951_782_400), "2000-02-29 08:00");
    }

    #[test]
    fn day_boundary_crossing() {
        assert_eq!(fmt_created(86_399), "1970-01-02 07:59");
    }

    #[test]
    fn unix_now_tracks_wall_clock() {
        let now = unix_now();
        assert!(now > 1_672_531_200, "unix_now={} 恒 0 变体", now);
        let sys = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        assert!(now <= sys + 5, "unix_now={} 不得超前系统时钟", now);
    }
}
