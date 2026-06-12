//! Civil-time helpers for parsing UTC instants and formatting fixed offsets.

const DAY: i64 = 86_400;

pub fn parse_instant(text: &str) -> Result<i64, String> {
    let b = text.as_bytes();
    let shape = b.len() == 17 || b.len() == 20;
    if !shape || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' || *b.last().unwrap() != b'Z' {
        return Err("instant must look like YYYY-MM-DDTHH:MM[:SS]Z".into());
    }
    let year = digits(&text[0..4])? as i32;
    let month = digits(&text[5..7])?;
    let day = digits(&text[8..10])?;
    let hour = digits(&text[11..13])?;
    let minute = digits(&text[14..16])?;
    let second = if b.len() == 20 {
        if b[16] != b':' {
            return Err("seconds need a colon".into());
        }
        digits(&text[17..19])?
    } else {
        0
    };
    validate(year, month, day, hour, minute, second)?;
    Ok(days_from_civil(year, month, day) * DAY + hour as i64 * 3600 + minute as i64 * 60 + second as i64)
}

fn digits(part: &str) -> Result<u32, String> {
    let mut value = 0u32;
    for b in part.bytes() {
        if !b.is_ascii_digit() {
            return Err("expected decimal digits".into());
        }
        value = value * 10 + (b - b'0') as u32;
    }
    Ok(value)
}

fn validate(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> Result<(), String> {
    if !(1970..=9999).contains(&year) {
        return Err("year must be between 1970 and 9999".into());
    }
    if !(1..=12).contains(&month) {
        return Err("month must be between 1 and 12".into());
    }
    if day == 0 || day > days_in_month(year, month) {
        return Err("day is out of range for the month".into());
    }
    if hour > 23 || minute > 59 || second > 59 {
        return Err("time is out of range".into());
    }
    Ok(())
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn is_leap(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { (year - 1) as i64 } else { year as i64 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (month as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    ((y + if m <= 2 { 1 } else { 0 }) as i32, m as u32, d as u32)
}

pub fn weekday_from_days(days: i64) -> u32 {
    (days + 4).rem_euclid(7) as u32
}

pub fn utc_year(instant: i64) -> i32 {
    civil_from_days(instant.div_euclid(DAY)).0
}

pub fn format_offset(minutes: i32) -> String {
    let sign = if minutes < 0 { '-' } else { '+' };
    let abs = minutes.abs();
    format!("{sign}{:02}:{:02}", abs / 60, abs % 60)
}

pub fn format_local(instant: i64, offset_minutes: i32) -> String {
    let local = instant + offset_minutes as i64 * 60;
    let days = local.div_euclid(DAY);
    let secs = local.rem_euclid(DAY);
    let (year, month, day) = civil_from_days(days);
    let hour = secs / 3600;
    let minute = (secs % 3600) / 60;
    let second = secs % 60;
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{}", year, month, day, hour, minute, second, format_offset(offset_minutes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_example_instant() {
        assert_eq!(parse_instant("2024-03-31T01:30Z").unwrap(), 1_711_848_600);
    }

    #[test]
    fn formats_berlin_summer() {
        assert_eq!(format_local(1_711_848_600, 120), "2024-03-31T03:30:00+02:00");
    }

    #[test]
    fn weekday_epoch_is_thursday() {
        assert_eq!(weekday_from_days(0), 4);
    }
}
