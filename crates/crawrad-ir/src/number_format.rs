//! **A number through a `DisplayFormat` mask** (#936, #126): the cell of a
//! grid column and the text of a dataset field read their format the same
//! way, so it lives here, under both.

use crawrad_note::note;

#[note("number-format-format-display")]
pub fn format_display(text: &str, mask: &str) -> String {
    if mask.is_empty() {
        return text.to_string();
    }
    let trimmed = text.trim();
    let Ok(val) = trimmed.parse::<f64>() else {
        return text.to_string();
    };
    if val.is_nan() || val.is_infinite() {
        return text.to_string();
    }

    let Some(first_digit) = mask.find(['0', '#']) else {
        return text.to_string();
    };
    let Some(last_digit) = mask.rfind(['0', '#']) else {
        return text.to_string();
    };

    let prefix = &mask[..first_digit];
    let suffix = &mask[last_digit + 1..];
    let pattern = &mask[first_digit..=last_digit];

    let (int_mask, frac_mask) = pattern.split_once('.').unwrap_or((pattern, ""));

    let use_grouping = int_mask.contains(',');
    let min_int_digits = int_mask.chars().filter(|&c| c == '0').count();
    let min_decimals = frac_mask.chars().filter(|&c| c == '0').count();
    let max_decimals = frac_mask.chars().filter(|&c| c == '0' || c == '#').count();

    let abs_val = val.abs();
    let factor = 10_f64.powi(max_decimals as i32);
    let rounded_scaled = (abs_val * factor + 0.5).floor();
    let rounded_val = rounded_scaled / factor;

    let formatted = if max_decimals == 0 {
        format!("{:.0}", rounded_val)
    } else {
        format!("{:.precision$}", rounded_val, precision = max_decimals)
    };

    let (raw_int, raw_frac) = formatted.split_once('.').unwrap_or((&formatted, ""));

    let mut int_part = raw_int.to_string();
    while int_part.len() < min_int_digits {
        int_part.insert(0, '0');
    }

    let mut dec_part = raw_frac.to_string();
    while dec_part.len() > min_decimals && dec_part.ends_with('0') {
        dec_part.pop();
    }

    let grouped_int = if use_grouping {
        group_digits(&int_part)
    } else {
        int_part
    };

    let is_zero =
        grouped_int.chars().all(|c| c == '0' || c == ',') && dec_part.chars().all(|c| c == '0');
    let sign = if val < 0.0 && !is_zero { "-" } else { "" };

    let dec_dot = if dec_part.is_empty() { "" } else { "." };

    format!("{prefix}{sign}{grouped_int}{dec_dot}{dec_part}{suffix}")
}

#[note("number-format-group-digits")]
pub fn group_digits(digits: &str) -> String {
    let bytes = digits.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len + len / 3);
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(b as char);
    }
    out
}
