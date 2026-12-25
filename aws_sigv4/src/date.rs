use crate::{Error, Result};

fn parse_ascii_digits_u8(b: &[u8]) -> Option<u8> {
  if b.len() != 2 || !b[0].is_ascii_digit() || !b[1].is_ascii_digit() {
    return None;
  }
  Some((b[0] - b'0') * 10 + (b[1] - b'0'))
}

fn parse_ascii_digits_year(b: &[u8]) -> Option<i64> {
  if b.len() != 4 || !b.iter().all(u8::is_ascii_digit) {
    return None;
  }
  let mut v = 0_i64;
  for &ch in b {
    v = v * 10 + i64::from(ch - b'0');
  }
  Some(v)
}

/// Converts UTC `(year, month, day, hour, minute, second)` to Unix seconds.
#[must_use]
pub fn unix_secs_from_utc(
  year: i64,
  month: u8,
  day: u8,
  hour: u8,
  minute: u8,
  second: u8,
) -> Option<i64> {
  if !(1..=12).contains(&month)
    || !(1..=31).contains(&day)
    || hour > 23
    || minute > 59
    || second > 59
  {
    return None;
  }
  let max_day = match month {
    4 | 6 | 9 | 11 => 30,
    2 => {
      let leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
      if leap { 29 } else { 28 }
    }
    _ => 31,
  };
  if day > max_day {
    return None;
  }
  let y = year - i64::from(month <= 2);
  let era = if y >= 0 { y } else { y - 399 } / 400;
  let yoe = (y - era * 400) as u64;
  let m = u64::from(month);
  let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + u64::from(day) - 1;
  let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
  let days = era * 146_097 + (doe as i64) - 719_468;
  Some(days * 86_400 + i64::from(hour) * 3_600 + i64::from(minute) * 60 + i64::from(second))
}

/// Converts Unix seconds to UTC `(year, month, day, hour, minute, second, weekday)`.
///
/// Uses Howard Hinnant's civil-from-days algorithm (`weekday`: `0` = Sunday .. `6` = Saturday).
#[must_use]
pub fn utc_components_from_secs(secs: i64) -> (i64, u8, u8, u8, u8, u8, u8) {
  let days = secs.div_euclid(86_400);
  let rem = secs.rem_euclid(86_400) as u32;
  let hour = (rem / 3_600) as u8;
  let minute = ((rem % 3_600) / 60) as u8;
  let second = (rem % 60) as u8;
  let weekday = (days + 4).rem_euclid(7) as u8;

  let z = days + 719_468;
  let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
  let doe = (z - era * 146_097) as u64;
  let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
  let y = (yoe as i64) + era * 400;
  let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
  let mp = (5 * doy + 2) / 153;
  let d = doy - (153 * mp + 2) / 5 + 1;
  let m = if mp < 10 { mp + 3 } else { mp - 9 };
  let year = y + i64::from(m <= 2);
  (year, m as u8, d as u8, hour, minute, second, weekday)
}

/// Parses an AWS SigV4 timestamp `YYYYMMDDTHHMMSSZ` into Unix seconds.
pub fn parse_amz_date(raw: &str) -> Result<i64> {
  let b = raw.as_bytes();
  if b.len() != 16 || b[8] != b'T' || b[15] != b'Z' {
    return Err(Error::MalformedAuth("invalid x-amz-date format"));
  }
  let year = parse_ascii_digits_year(&b[0..4]).ok_or(Error::MalformedAuth("invalid year"))?;
  let month = parse_ascii_digits_u8(&b[4..6]).ok_or(Error::MalformedAuth("invalid month"))?;
  let day = parse_ascii_digits_u8(&b[6..8]).ok_or(Error::MalformedAuth("invalid day"))?;
  let hour = parse_ascii_digits_u8(&b[9..11]).ok_or(Error::MalformedAuth("invalid hour"))?;
  let minute = parse_ascii_digits_u8(&b[11..13]).ok_or(Error::MalformedAuth("invalid minute"))?;
  let second = parse_ascii_digits_u8(&b[13..15]).ok_or(Error::MalformedAuth("invalid second"))?;
  unix_secs_from_utc(year, month, day, hour, minute, second)
    .ok_or(Error::MalformedAuth("invalid UTC calendar date"))
}

/// Formats Unix seconds as `(YYYYMMDD, YYYYMMDDTHHMMSSZ)`.
#[must_use]
pub fn format_amz_date(unix_sec: i64) -> (String, String) {
  let (year, month, day, hour, minute, second, _) = utc_components_from_secs(unix_sec);
  let date = format!("{year:04}{month:02}{day:02}");
  let amz_date = format!("{date}T{hour:02}{minute:02}{second:02}Z");
  (date, amz_date)
}
