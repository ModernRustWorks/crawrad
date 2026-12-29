//! The rules of the budget, with no screen: months, money and bars.

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// A month of a year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Month {
    year: i32,
    /// 0 is January.
    index: u8,
}

impl Default for Month {
    fn default() -> Self {
        Self {
            year: 2000,
            index: 0,
        }
    }
}

impl Month {
    /// The month of a day written as `YYYY-MM-DD`.
    pub fn of(day: &str) -> Option<Self> {
        let mut parts = day.split('-');
        let year = parts.next()?.parse().ok()?;
        let month: u8 = parts.next()?.parse().ok()?;
        (1..=12).contains(&month).then_some(Self {
            year,
            index: month - 1,
        })
    }

    /// The month `count` after this one, or before it when negative.
    pub fn plus(self, count: i32) -> Self {
        let all = self.year * 12 + i32::from(self.index) + count;
        Self {
            year: all.div_euclid(12),
            index: u8::try_from(all.rem_euclid(12)).unwrap_or(0),
        }
    }

    /// Its first day, as `YYYY-MM-DD`.
    pub fn first_day(self) -> String {
        format!("{:04}-{:02}-01", self.year, self.index + 1)
    }

    /// `December 2026`.
    pub fn title(self) -> String {
        format!("{} {}", MONTHS[usize::from(self.index)], self.year)
    }

    /// The day a new entry starts on: today, or the first day of another month.
    pub fn day_for_new(self, today: &str) -> String {
        if Self::of(today) == Some(self) {
            today.to_string()
        } else {
            self.first_day()
        }
    }
}

/// An amount as the database adds it up, in cents: `12.5` is 1250.
pub fn cents(text: &str) -> i64 {
    let value: f64 = text.trim().parse().unwrap_or(0.0);
    (value * 100.0).round() as i64
}

/// Cents as a person reads them: `-1,234.50`.
pub fn money(cents: i64) -> String {
    let (whole, rest) = (cents.unsigned_abs() / 100, cents.unsigned_abs() % 100);
    let digits = whole.to_string();
    let mut text = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    let sign = if cents < 0 { "-" } else { "" };
    format!("{sign}{text}.{rest:02}")
}

/// What was typed as an amount, with the point the database keeps: a comma is
/// taken as one when it stands where the cents start.
pub fn amount_typed(text: &str) -> String {
    let text = text.trim().replace(' ', "");
    match text.rfind([',', '.']) {
        Some(at) if text.len() - at <= 3 => {
            let whole = text[..at].replace([',', '.'], "");
            format!("{whole}.{}", &text[at + 1..])
        }
        _ => text.replace([',', '.'], ""),
    }
}

#[cfg(test)]
#[path = "../test/budget/test.rs"]
mod tests;
