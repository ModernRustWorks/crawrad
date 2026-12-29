//! Local clock queries from the operating system.
//!
//! The time zone comes from the system: `GetLocalTime` on Windows, `localtime_r`
//! on Linux, macOS, Android and iOS. A browser has neither, and there it is UTC.

use crawrad_note::note;
#[note("clock-hh-mm")]
pub fn hh_mm(hour: u32, minute: u32) -> String {
    format!("{hour:02}:{minute:02}")
}

pub fn hh_mm_ss(hour: u32, minute: u32, second: u32) -> String {
    format!("{hour:02}:{minute:02}:{second:02}")
}

/// A moment of the local clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Moment {
    year: i64,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
}

#[note("clock-local-hh-mm")]
pub fn local_hh_mm() -> String {
    let now = local_now();
    hh_mm(now.hour, now.minute)
}

pub fn local_hh_mm_ss() -> String {
    let now = local_now();
    hh_mm_ss(now.hour, now.minute, now.second)
}

#[note("clock-local-date")]
pub fn local_date() -> String {
    let Moment {
        year, month, day, ..
    } = local_now();
    format!("{year:04}-{month:02}-{day:02}")
}

#[note("clock-local-stamp")]
pub fn local_stamp() -> String {
    format!("{} {}", local_date(), local_hh_mm())
}

#[cfg(windows)]
fn local_now() -> Moment {
    let mut st = windows_sys::Win32::Foundation::SYSTEMTIME::default();
    // SAFETY: `GetLocalTime` fills the `SYSTEMTIME` it is given.
    unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut st) };
    Moment {
        year: st.wYear.into(),
        month: st.wMonth.into(),
        day: st.wDay.into(),
        hour: st.wHour.into(),
        minute: st.wMinute.into(),
        second: st.wSecond.into(),
    }
}

/// The clock of the system in its time zone; `None` when it cannot tell.
#[cfg(unix)]
fn local_tm() -> Option<libc::tm> {
    let seconds = libc::time_t::try_from(utc_seconds()?).ok()?;
    // SAFETY: a `tm` of zeros is a valid value; `localtime_r` writes it, or
    // returns null.
    unsafe {
        let mut tm: libc::tm = core::mem::zeroed();
        (!libc::localtime_r(&seconds, &mut tm).is_null()).then_some(tm)
    }
}

#[cfg(unix)]
fn local_now() -> Moment {
    let part = |v: libc::c_int| u32::try_from(v).unwrap_or(0);
    local_tm().map_or(utc_moment(0), |tm| Moment {
        year: i64::from(tm.tm_year) + 1900,
        month: part(tm.tm_mon) + 1,
        day: part(tm.tm_mday),
        hour: part(tm.tm_hour),
        minute: part(tm.tm_min),
        second: part(tm.tm_sec),
    })
}

#[cfg(not(any(windows, unix)))]
fn local_now() -> Moment {
    utc_moment(0)
}

/// `seconds` since 1970, with no time zone.
#[cfg(not(windows))]
fn utc_moment(seconds: i64) -> Moment {
    let (year, month, day) = civil_from_days(seconds.div_euclid(86_400));
    let rest = u32::try_from(seconds.rem_euclid(86_400)).unwrap_or(0);
    Moment {
        year,
        month,
        day,
        hour: rest / 3600,
        minute: rest / 60 % 60,
        second: rest % 60,
    }
}

#[note("clock-civil-from-days")]
pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

#[note("clock-days-from-civil")]
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = i64::from(if m > 2 { m - 3 } else { m + 9 });
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[note("clock-local-offset-seconds")]
pub fn local_offset_seconds() -> i64 {
    let Some(utc) = utc_seconds() else { return 0 };
    let now = local_now();
    let local = days_from_civil(now.year, now.month, now.day) * 86_400
        + i64::from(now.hour * 3600 + now.minute * 60 + now.second);
    // to the minute: the two clocks are read one after the other
    (local - utc + 30).div_euclid(60) * 60
}

/// The seconds since 1970; `None` in a browser, whose Rust has no clock.
fn utc_seconds() -> Option<i64> {
    if cfg!(target_family = "wasm") {
        return None;
    }
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.ok().and_then(|d| i64::try_from(d.as_secs()).ok())
}

#[cfg(test)]
#[path = "test/clock/test.rs"]
mod tests;
