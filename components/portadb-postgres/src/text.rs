//! The types PostgreSQL has and `Value` does not, as text: exact numbers, days and times,
//! UUIDs, JSON and enumerations, from the bytes the server sends.

use sqlx::TypeInfo as _;
use sqlx::postgres::{PgTypeInfo, PgTypeKind};

/// `bytes`, a value of the type `info`, as the text that writes it back. `None` when the
/// type is not one of those, or the bytes are not of it.
pub(crate) fn text_of(info: &PgTypeInfo, bytes: &[u8]) -> Option<String> {
    if matches!(info.kind(), PgTypeKind::Enum(_)) {
        return plain(bytes);
    }
    match info.name() {
        "NUMERIC" => numeric(bytes),
        "UUID" => uuid(bytes),
        "JSON" | "XML" | "\"CHAR\"" => plain(bytes),
        // A byte with the version of the format, which is 1, and the text.
        "JSONB" => plain(bytes.strip_prefix(&[1])?),
        "INTERVAL" => interval(bytes),
        _ => None,
    }
}

/// The days, or times, that PostgreSQL keeps after every other and before every other.
pub(crate) fn endless(info: &PgTypeInfo, bytes: &[u8]) -> Option<&'static str> {
    let (first, last) = match info.name() {
        "DATE" => (&i32::MIN.to_be_bytes()[..], &i32::MAX.to_be_bytes()[..]),
        "TIMESTAMP" | "TIMESTAMPTZ" => (&i64::MIN.to_be_bytes()[..], &i64::MAX.to_be_bytes()[..]),
        _ => return None,
    };
    if bytes == first {
        Some("-infinity")
    } else if bytes == last {
        Some("infinity")
    } else {
        None
    }
}

fn plain(bytes: &[u8]) -> Option<String> {
    std::str::from_utf8(bytes).ok().map(str::to_string)
}

/// Four decimal digits at a time, the first of them `weight` groups before the point. Every
/// digit is kept: no Rust number has room for them all.
fn numeric(bytes: &[u8]) -> Option<String> {
    let mut words = bytes
        .chunks_exact(2)
        .map(|two| u16::from_be_bytes([two[0], two[1]]));
    let count = usize::from(words.next()?);
    let weight = i32::from(words.next()?.cast_signed());
    let sign = words.next()?;
    let scale = usize::from(words.next()?);
    match sign {
        0 | 0x4000 => {}
        0xC000 => return Some("NaN".to_string()),
        0xD000 => return Some("Infinity".to_string()),
        0xF000 => return Some("-Infinity".to_string()),
        _ => return None,
    }
    let groups: Vec<u16> = words.collect();
    if groups.len() != count {
        return None;
    }
    let group = |place: i32| {
        usize::try_from(weight - place)
            .ok()
            .and_then(|at| groups.get(at))
            .copied()
            .unwrap_or(0)
    };

    let mut text = String::new();
    if sign == 0x4000 {
        text.push('-');
    }
    text.push_str(&group(weight.max(0)).to_string());
    for place in (0..weight).rev() {
        text.push_str(&format!("{:04}", group(place)));
    }
    if scale > 0 {
        text.push('.');
        let mut decimals = String::new();
        let mut place = -1;
        while decimals.len() < scale {
            decimals.push_str(&format!("{:04}", group(place)));
            place -= 1;
        }
        text.push_str(&decimals[..scale]);
    }
    Some(text)
}

fn uuid(bytes: &[u8]) -> Option<String> {
    if bytes.len() != 16 {
        return None;
    }
    let mut text = String::with_capacity(36);
    for (i, byte) in bytes.iter().enumerate() {
        if matches!(i, 4 | 6 | 8 | 10) {
            text.push('-');
        }
        text.push_str(&format!("{byte:02x}"));
    }
    Some(text)
}

/// Microseconds, days and months, each with a sign of its own, as PostgreSQL writes them:
/// `1 year 2 mons 3 days 04:05:06`.
fn interval(bytes: &[u8]) -> Option<String> {
    let micros = i64::from_be_bytes(bytes.get(..8)?.try_into().ok()?);
    let days = i32::from_be_bytes(bytes.get(8..12)?.try_into().ok()?);
    let months = i32::from_be_bytes(bytes.get(12..16)?.try_into().ok()?);

    let mut parts: Vec<String> = Vec::new();
    for (count, one) in [(months / 12, "year"), (months % 12, "mon"), (days, "day")] {
        match count {
            0 => {}
            1 => parts.push(format!("1 {one}")),
            _ => parts.push(format!("{count} {one}s")),
        }
    }
    if micros != 0 || parts.is_empty() {
        let sign = if micros < 0 { "-" } else { "" };
        let all = micros.unsigned_abs();
        let seconds = all / 1_000_000;
        let mut time = format!(
            "{sign}{:02}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        );
        if all % 1_000_000 != 0 {
            time.push_str(format!(".{:06}", all % 1_000_000).trim_end_matches('0'));
        }
        parts.push(time);
    }
    Some(parts.join(" "))
}

#[cfg(test)]
#[path = "test/text/test.rs"]
mod test;
