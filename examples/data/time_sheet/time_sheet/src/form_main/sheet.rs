//! The rules of the time sheet, with no screen: weeks, times and the export.

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Minutes in a day: no entry is longer.
pub const DAY: i64 = 24 * 60;

/// A week, from Monday to Sunday.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Week {
    /// Its Monday, counted in days from 1970-01-01.
    monday: i64,
}

impl Week {
    /// The week of a day written as `YYYY-MM-DD`.
    pub fn of(day: &str) -> Option<Self> {
        // 1970-01-01 was a Thursday
        let day = days_from(day)?;
        Some(Self {
            monday: day - (day + 3).rem_euclid(7),
        })
    }

    /// The week `count` after this one, or before it when negative.
    pub fn plus(self, count: i64) -> Self {
        Self {
            monday: self.monday + count * 7,
        }
    }

    /// Its day `at`, as `YYYY-MM-DD`: 0 is Monday, and 7 the Monday after.
    pub fn day(self, at: i64) -> String {
        let (year, month, day) = date_of(self.monday + at);
        format!("{year:04}-{month:02}-{day:02}")
    }

    /// `28 Dec 2026 - 3 Jan 2027`, with nothing said twice.
    pub fn title(self) -> String {
        let (from_year, from_month, from) = date_of(self.monday);
        let (year, month, to) = date_of(self.monday + 6);
        let end = format!("{to} {} {year}", MONTHS[month - 1]);
        if (from_year, from_month) == (year, month) {
            format!("{from} - {end}")
        } else if from_year == year {
            format!("{from} {} - {end}", MONTHS[from_month - 1])
        } else {
            format!("{from} {} {from_year} - {end}", MONTHS[from_month - 1])
        }
    }

    /// The day a new entry starts on: today, or the Monday of another week.
    pub fn day_for_new(self, today: &str) -> String {
        if Self::of(today) == Some(self) {
            today.to_string()
        } else {
            self.day(0)
        }
    }
}

/// The day of the month in `2026-12-28`: `28`.
pub fn day_of_month(day: &str) -> &str {
    day.rsplit('-').next().unwrap_or(day).trim_start_matches('0')
}

/// Days from 1970-01-01 to `YYYY-MM-DD`, in the calendar of today.
fn days_from(text: &str) -> Option<i64> {
    let mut parts = text.split('-').map(|part| part.parse::<i64>().ok());
    let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    // the year is counted from March, so the leap day is its last one
    let year = if month <= 2 { year - 1 } else { year };
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let all = year * 365 + year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400);
    Some(all + of_year - 719_468)
}

/// The year, the month (1 to 12) and the day of a count of days.
fn date_of(days: i64) -> (i64, usize, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let of_era = days.rem_euclid(146_097);
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    let year = year + era * 400 + i64::from(month <= 2);
    (year, usize::try_from(month).unwrap_or(1), day)
}

/// Minutes as a person reads them: `1:05`.
pub fn time(minutes: i64) -> String {
    format!("{}:{:02}", minutes / 60, minutes % 60)
}

/// Seconds on the clock: `1:05:09`.
pub fn clock(seconds: u64) -> String {
    let (minutes, seconds) = (seconds / 60, seconds % 60);
    format!("{}:{:02}:{seconds:02}", minutes / 60, minutes % 60)
}

/// The minutes to keep for the seconds worked: at least one.
pub fn minutes_worked(seconds: u64) -> i64 {
    let minutes = (seconds + 30) / 60;
    i64::try_from(minutes).unwrap_or(DAY).clamp(1, DAY)
}

/// The minutes in what was typed: `1:30`, `1.5`, `1,5`, `2` and `2h` are hours,
/// `45m` is minutes.
pub fn minutes_typed(text: &str) -> Option<i64> {
    let text = text.trim().to_lowercase().replace(' ', "").replace(',', ".");
    let minutes = if let Some((hours, minutes)) = text.split_once(':') {
        let (hours, minutes): (i64, i64) = (hours.parse().ok()?, minutes.parse().ok()?);
        ((0..60).contains(&minutes) && (0..=24).contains(&hours)).then_some(hours * 60 + minutes)?
    } else if let Some(minutes) = text.strip_suffix('m') {
        minutes.parse().ok()?
    } else {
        let hours: f64 = text.strip_suffix('h').unwrap_or(&text).parse().ok()?;
        (0.0..=24.0).contains(&hours).then_some((hours * 60.0).round() as i64)?
    };
    (1..=DAY).contains(&minutes).then_some(minutes)
}

/// The time of day in what was typed: `9`, `930` and `9:30` become `09:30`.
pub fn hour_typed(text: &str) -> Option<String> {
    let text = text.trim();
    let (hour, minute) = match text.split_once(':') {
        Some(parts) => parts,
        None if text.len() > 2 && text.is_ascii() => text.split_at(text.len() - 2),
        None => (text, "0"),
    };
    let (hour, minute): (u8, u8) = (hour.parse().ok()?, minute.parse().ok()?);
    (hour < 24 && minute < 60).then(|| format!("{hour:02}:{minute:02}"))
}

/// The colour in `#RRGGBB`.
pub fn colour(text: &str) -> Option<[u8; 3]> {
    let hex = text.strip_prefix('#').filter(|hex| hex.len() == 6)?;
    let all = u32::from_str_radix(hex, 16).ok()?;
    let [_, red, green, blue] = all.to_be_bytes();
    Some([red, green, blue])
}

/// One line of the spreadsheet: a text with a comma or a quote goes in quotes.
pub fn csv_line(cells: &[&str]) -> String {
    let cells = cells.iter().map(|cell| {
        // a spreadsheet would run a text that starts like a formula
        let formula = cell.starts_with(['=', '+', '-', '@']);
        let cell = if formula { format!("'{cell}") } else { (*cell).to_string() };
        if cell.contains([',', '"', '\n']) {
            format!("\"{}\"", cell.replace('"', "\"\""))
        } else {
            cell
        }
    });
    cells.collect::<Vec<_>>().join(",") + "\r\n"
}

#[cfg(test)]
#[path = "../test/sheet/test.rs"]
mod tests;
