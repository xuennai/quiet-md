//! Wall-clock time and civil dates, with the system time zone's rules.

use jiff::{Timestamp, civil::{Date, DateTime}, tz::{Offset, TimeZone}};

/// Wall-clock unix seconds.
pub fn now() -> u64 {
    web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

const EPOCH: Date = Date::constant(1970, 1, 1);
const DAY: i64 = 86_400;

fn date_parts(date: Date) -> (i64, u32, u32) {
    (i64::from(date.year()), date.month() as u32, date.day() as u32)
}

fn zone() -> TimeZone { TimeZone::system() }

/// Local civil time at a unix timestamp.
pub fn civil(secs: u64) -> (i64, u32, u32, u32, u32) {
    let time = Timestamp::from_second(i64::try_from(secs).unwrap_or(i64::MAX)).unwrap_or(Timestamp::MAX).to_zoned_datetime(zone());
    let (y, m, d) = date_parts(time.date());
    (y, m, d, time.hour() as u32, time.minute() as u32)
}

/// Civil date of a day number since 1970-01-01, clamped to the supported calendar.
pub fn from_days(days: i64) -> (i64, u32, u32) {
    date_parts(EPOCH.saturating_add(jiff::SignedDuration::from_secs(days.saturating_mul(DAY))))
}

/// Days since 1970-01-01. A day outside its month rolls into the adjacent month.
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let first = Date::new(y.clamp(-9999, 9999) as i16, m.clamp(1, 12) as i8, 1).unwrap();
    first.duration_since(EPOCH).as_secs() / DAY + i64::from(d) - 1
}

fn datetime(y: i64, m: u32, d: u32, h: u32, mi: u32, sec: u32) -> Option<DateTime> {
    DateTime::new(y.try_into().ok()?, m.try_into().ok()?, d.try_into().ok()?, h.try_into().ok()?, mi.try_into().ok()?, sec.try_into().ok()?, 0).ok()
}

/// Unix seconds of a local date and time. On a DST fold choose the earlier
/// occurrence, and in a gap move forward by the change in offset.
pub fn local_to_unix(y: i64, m: u32, d: u32, h: u32, mi: u32) -> i64 {
    datetime(y, m, d, h, mi, 0).and_then(|dt| zone().to_timestamp(dt).ok()).map_or(0, Timestamp::as_second)
}

/// Local wall-clock milliseconds, at the offset in effect at `unix_ms`.
pub fn local_wall_ms(unix_ms: i64) -> i64 {
    Timestamp::from_millisecond(unix_ms).map_or(unix_ms, |ts| unix_ms + i64::from(zone().to_offset(ts).seconds()) * 1000)
}

/// A local wall-clock value interpreted using the same DST rule as `local_to_unix`.
pub fn wall_to_unix_ms(wall_ms: i64) -> i64 {
    Timestamp::from_millisecond(wall_ms).ok()
        .and_then(|ts| zone().to_timestamp(ts.to_zoned_datetime(TimeZone::UTC).datetime()).ok())
        .map_or(wall_ms, Timestamp::as_millisecond)
}

/// Unix seconds of a date as front matter writes one: `2024-03-05` or
/// `2024/03/05`, then optionally ` 14:30`, `T14:30:00`, fractions of a
/// second, and a zone (`Z`, `+08:00`, `+0800`, `-5`); quoted or not. With no
/// zone it is local time, and a date alone is local midnight. None for
/// anything else, or a date that does not exist.
pub fn parse_date(s: &str) -> Option<u64> {
    let s = s.trim();
    let s = if let Some(q @ ('"' | '\'')) = s.chars().next() { s.get(1..)?.strip_suffix(q)?.trim() } else { s };
    let num = |t: &str, min: usize, max: usize| (t.len() >= min && t.len() <= max && t.bytes().all(|b| b.is_ascii_digit())).then(|| t.parse::<u32>().ok()).flatten();
    let (date, rest) = match s.find(['T', 't', ' ']) { Some(i) => (&s[..i], s[i + 1..].trim_start()), None => (s, "") };
    let sep = if date.contains('/') { '/' } else { '-' };
    let mut d = date.split(sep);
    let (y, m, day) = (num(d.next()?, 4, 4)? as i64, num(d.next()?, 1, 2)?, num(d.next()?, 1, 2)?);
    if d.next().is_some() || (rest.is_empty() && date.len() < s.len()) { return None; }
    let (mut h, mut mi, mut sec, mut zone) = (0, 0, 0, None);
    if !rest.is_empty() {
        // The time, then what is left is the zone.
        let end = rest.find(|c: char| !(c.is_ascii_digit() || c == ':' || c == '.')).unwrap_or(rest.len());
        let (time, z) = (&rest[..end], rest[end..].trim());
        let mut t = time.split(':');
        h = num(t.next()?, 1, 2)?;
        mi = num(t.next()?, 2, 2)?;
        if let Some(x) = t.next() {
            let (seconds, fraction) = x.split_once('.').unwrap_or((x, "0"));
            if fraction.is_empty() || !fraction.bytes().all(|b| b.is_ascii_digit()) { return None; }
            sec = num(seconds, 2, 2)?;
        }
        if t.next().is_some() || sec > 60 { return None; }
        if z == "Z" || z == "z" { zone = Some(0); }
        else if !z.is_empty() {
            let sign = match z.as_bytes()[0] { b'+' => 1, b'-' => -1, _ => return None };
            let z = &z[1..];
            let (zh, zm) = match z.split_once(':') { Some((a, b)) => (num(a, 1, 2)?, num(b, 2, 2)?), None if z.len() == 4 && z.is_ascii() => (num(&z[..2], 2, 2)?, num(&z[2..], 2, 2)?), None => (num(z, 1, 2)?, 0) };
            if zh > 14 || zm > 59 { return None; }
            zone = Some(sign * (zh as i64 * 3600 + zm as i64 * 60));
        }
    }
    let dt = datetime(y, m, day, h, mi, sec.min(59))?;
    let t = match zone {
        Some(off) => Offset::from_seconds(off as i32).ok()?.to_timestamp(dt).ok()?,
        None => self::zone().to_timestamp(dt).ok()?,
    };
    u64::try_from(t.as_second() + i64::from(sec == 60)).ok()
}

/// Strict `YYYY-MM-DD` (1–2 digit month/day), validated against the calendar.
pub fn parse_ymd(s: &str) -> Option<(i64, u32, u32)> {
    let mut p = s.split('-');
    let (y, m, d) = (p.next()?, p.next()?, p.next()?);
    if p.next().is_some()
        || y.len() != 4
        || m.is_empty()
        || d.is_empty()
        || m.len() > 2
        || d.len() > 2
        || !y.as_bytes().iter().chain(m.as_bytes()).chain(d.as_bytes()).all(u8::is_ascii_digit)
    {
        return None;
    }
    let (y, m, d): (i64, u32, u32) = (y.parse().ok()?, m.parse().ok()?, d.parse().ok()?);
    ((1..=12).contains(&m) && (1..=days_in_month(y, m)).contains(&d)).then_some((y, m, d))
}

pub fn days_in_month(y: i64, m: u32) -> u32 {
    Date::new(y.clamp(-9999, 9999) as i16, m.clamp(1, 12) as i8, 1).unwrap().days_in_month() as u32
}

/// 0 = Monday … 6 = Sunday, of a day number since 1970-01-01.
pub fn weekday_of_days(days: i64) -> u32 {
    (days + 3).rem_euclid(7) as u32
}

/// 0 = Monday … 6 = Sunday.
pub fn weekday(y: i64, m: u32, d: u32) -> u32 {
    weekday_of_days(days_from_civil(y, m, d))
}

/// Wall-clock unix milliseconds.
pub fn now_ms() -> u64 {
    web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

pub fn local_offset() -> i64 {
    let now = Timestamp::from_second(now() as i64).unwrap_or(Timestamp::UNIX_EPOCH);
    i64::from(zone().to_offset(now).seconds())
}

/// `format` with the local date and time of unix `secs` filled in, for the names quick notes
/// get: `YYYY` `YY` `MM` `DD` `HH` `mm` `ss`, the longest first; text in `[…]` stays as written.
pub fn expand_date(format: &str, secs: u64) -> String {
    let (y, mo, d, h, mi) = civil(secs);
    let mut out = String::new();
    let mut rest = format;
    while let Some(c) = rest.chars().next() {
        if c == '[' && let Some(end) = rest.find(']') { out.push_str(&rest[1..end]); rest = &rest[end + 1..]; continue }
        match ["YYYY", "YY", "MM", "DD", "HH", "mm", "ss"].into_iter().find(|t| rest.starts_with(t)) {
            Some(t) => {
                let n = match t { "YYYY" => y, "YY" => y.rem_euclid(100), "MM" => mo as i64, "DD" => d as i64, "HH" => h as i64, "mm" => mi as i64, _ => (secs % 60) as i64 };
                out.push_str(&format!("{n:0w$}", w = t.len()));
                rest = &rest[t.len()..];
            }
            None => { out.push(c); rest = &rest[c.len_utf8()..]; }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{expand_date, local_to_unix, parse_date};

    #[test]
    fn civil_calendar_and_dst_disambiguation() {
        use super::{datetime, days_from_civil, from_days};
        use jiff::tz::TimeZone;
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(from_days(-1), (1969, 12, 31));
        assert_eq!(from_days(days_from_civil(2000, 2, 29)), (2000, 2, 29));
        let zone = TimeZone::get("America/New_York").unwrap();
        let resolve = |m, d, h| zone.to_timestamp(datetime(2024, m, d, h, 30, 0).unwrap()).unwrap().to_zoned_datetime(zone.clone());
        let spring = resolve(3, 10, 2);
        assert_eq!((spring.hour(), spring.offset().seconds()), (3, -4 * 3600));
        let fall = resolve(11, 3, 1);
        assert_eq!((fall.hour(), fall.offset().seconds()), (1, -4 * 3600));
    }

    #[test]
    fn front_matter_dates() {
        let local = |y, m, d, h, mi| local_to_unix(y, m, d, h, mi) as u64;
        let utc = 1_709_649_000; // 2024-03-05T14:30:00Z
        for (s, want) in [
            ("2024-03-05", Some(local(2024, 3, 5, 0, 0))),
            ("2024/03/05", Some(local(2024, 3, 5, 0, 0))),
            ("2024-3-5", Some(local(2024, 3, 5, 0, 0))),
            ("2024-03-05 14:30", Some(local(2024, 3, 5, 14, 30))),
            ("2024-03-05 14:30:00", Some(local(2024, 3, 5, 14, 30))),
            ("2024-03-05T14:30:07", Some(local(2024, 3, 5, 14, 30) + 7)),
            ("2024-03-05T14:30:00Z", Some(utc)),
            ("2024-03-05t14:30:00.123z", Some(utc)),
            ("2024-03-05T14:30:00+08:00", Some(utc - 8 * 3600)),
            ("2024-03-05T14:30:00+0800", Some(utc - 8 * 3600)),
            ("2024-03-05T14:30:00-05:30", Some(utc + 5 * 3600 + 1800)),
            // YAML's own timestamps: a space before the zone, an hour alone.
            ("2024-03-05 14:30:00.10 -5", Some(utc + 5 * 3600)),
            ("\"2024-03-05T14:30:00Z\"", Some(utc)),
            ("'2024-03-05'", Some(local(2024, 3, 5, 0, 0))),
            ("  2024-03-05T14:30:00Z  ", Some(utc)),
        ] {
            assert_eq!(parse_date(s), want, "{s}");
        }
        for bad in ["", "soon", "2024", "2024-03", "2024-13-01", "2024-02-30", "2023-02-29", "24-03-05", "2024-03-05 25:00", "2024-03-05 14:3", "2024-03-05T14:30:00+15:00", "2024-03-05 tomorrow", "2024.03.05", "2024-03-05-06", "1969-12-31T00:00:00Z", "[2024-03-05]"] {
            assert_eq!(parse_date(bad), None, "{bad}");
        }
        assert_eq!(parse_date("2024-02-29"), Some(local(2024, 2, 29, 0, 0)), "a leap day");
    }

    #[test]
    fn quick_note_names() {
        let t = local_to_unix(2026, 11, 7, 9, 5) as u64 + 3;
        for (format, want) in [
            ("YYYYMMDD", "20261107"),
            ("YYYY-MM-DD HHmm", "2026-11-07 0905"),
            ("YY.MM.DD HH:mm:ss", "26.11.07 09:05:03"),
            ("Memo YYYYMMDD", "Memo 20261107"),
            ("[Summary] DD", "Summary 07"),
            ("Summary", "Su05ary"),
            ("日记 YYYY年MM月DD日", "日记 2026年11月07日"),
            ("[unclosed", "[unclosed"),
            ("", ""),
        ] {
            assert_eq!(expand_date(format, t), want, "{format}");
        }
    }
}
