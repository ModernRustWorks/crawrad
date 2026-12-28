//! What is written over the race.

use crawrad_runtime_makepad::game::{Sketch, Vec4};

use super::race::{LENGTH, REGION, Race, TOP_SPEED};
use super::regions::{REGIONS, clear, rgb};

const WHITE: Vec4 = rgb(0xffffff);
const SOFT: Vec4 = rgb(0xb9c0e0);
const GOLD: Vec4 = rgb(0xffd166);
const ALARM: Vec4 = rgb(0xff5a6e);
const DARK: Vec4 = rgb(0x0a0c18);

/// A text with its middle at `x`, and a shadow for it to be read over any sky.
pub fn title(sketch: &mut Sketch, (x, y): (f64, f64), text: &str, size: f64, color: Vec4) {
    let deep = (size * 0.05).max(1.0);
    sketch.text_aligned((x + deep, y + deep), 0.5, text, size, clear(DARK, 0.6));
    sketch.text_aligned((x, y), 0.5, text, size, color);
}

/// A plate that darkens what is behind a text.
pub fn plate(sketch: &mut Sketch, (x, y): (f64, f64), (w, h): (f64, f64), opacity: f64) {
    sketch.rect(x, y, w, h, clear(DARK, opacity));
}

/// The clock, the speed, the points and how much of the road is done.
pub fn driving(sketch: &mut Sketch, race: &Race, clock: f64) {
    plate(sketch, (16.0, 14.0), (150.0, 58.0), 0.5);
    sketch.text(28.0, 20.0, "TIME", 10.0, SOFT);
    let few = race.time_left < 10.0;
    let color = if few && clock.fract() < 0.5 {
        ALARM
    } else {
        WHITE
    };
    let time = format!("{:.1}", race.time_left);
    sketch.text_aligned((154.0, 28.0), 1.0, time, 24.0, color);

    plate(sketch, (634.0, 14.0), (150.0, 58.0), 0.5);
    sketch.text(646.0, 20.0, "KM/H", 10.0, SOFT);
    let speed = format!("{:.0}", race.speed / TOP_SPEED * 300.0);
    sketch.text_aligned((772.0, 28.0), 1.0, speed, 24.0, WHITE);

    plate(sketch, (250.0, 14.0), (300.0, 58.0), 0.5);
    sketch.text_aligned((400.0, 18.0), 0.5, thousands(race.points()), 18.0, GOLD);
    progress(sketch, race, (270.0, 54.0), 260.0);
    let passed = match race.passed {
        1 => "1 car passed".to_string(),
        many => format!("{many} cars passed"),
    };
    plate(sketch, (634.0, 76.0), (150.0, 24.0), 0.35);
    sketch.text_aligned((772.0, 80.0), 1.0, passed, 10.5, WHITE);
}

/// What was told to the player, going away.
pub fn notice(sketch: &mut Sketch, race: &Race) {
    let (text, left) = &race.notice;
    if *left > 0.0 {
        let color = clear(WHITE, left.min(1.0));
        title(sketch, (400.0, 128.0), text, 26.0, color);
    }
}

/// The road from its start to the finish, a piece for each region.
fn progress(sketch: &mut Sketch, race: &Race, (x, y): (f64, f64), wide: f64) {
    let piece = wide / REGIONS.len() as f64;
    for (number, region) in REGIONS.iter().enumerate() {
        let left = x + number as f64 * piece;
        let done = (race.position / REGION - number as f64).clamp(0.0, 1.0);
        sketch.rect(left, y, piece - 3.0, 6.0, clear(WHITE, 0.22));
        sketch.rect(left, y, (piece - 3.0) * done, 6.0, region.colours.border[0]);
    }
    let here = x + (race.position / LENGTH).min(1.0) * wide;
    sketch.rect(here - 2.0, y - 3.0, 4.0, 12.0, WHITE);
}

/// What the player reads when the race is over, or is waiting.
pub fn results(sketch: &mut Sketch, race: &Race, best: u64, is_record: bool) {
    let rows = [
        ("Distance", format!("{:.2} km", race.km())),
        ("Cars passed", race.passed.to_string()),
        ("Time left", format!("{:.1} s", race.time_left)),
        ("Points", thousands(race.points())),
    ];
    for (row, (name, value)) in (0..).zip(&rows) {
        let y = 262.0 + f64::from(row) * 34.0;
        let last = row == 3;
        let (size, color) = if last { (18.0, GOLD) } else { (15.0, WHITE) };
        sketch.text(262.0, y, *name, size, if last { GOLD } else { SOFT });
        sketch.text_aligned((538.0, y), 1.0, value.as_str(), size, color);
    }
    let (text, color) = if is_record {
        ("NEW RECORD".to_string(), GOLD)
    } else {
        (format!("Best: {}", thousands(best)), SOFT)
    };
    title(sketch, (400.0, 408.0), &text, 18.0, color);
}

/// A number with a space between the thousands.
pub fn thousands(number: u64) -> String {
    let digits = number.to_string();
    let mut all = String::new();
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (digits.len() - place).is_multiple_of(3) {
            all.push(' ');
        }
        all.push(digit);
    }
    all
}

#[cfg(test)]
#[path = "../../test/hud/test.rs"]
mod tests;
