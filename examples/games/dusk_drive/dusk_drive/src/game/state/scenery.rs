//! The sky, the mountains, what stands beside the road, and the weather.

use crawrad_runtime_makepad::game::{Sketch, Vec4};

use super::art::{disc, disc_of};
use super::race::{Race, TOP_SPEED};
use super::regions::{Colours, Fade, Growth, clear, mix, rgb};
use super::road::{HORIZON, Spot, heading};

const WIDE: f64 = 800.0;

/// A number by chance from 0 to 1 that is always the same for the same `seed`.
fn chance(seed: usize) -> f64 {
    let mixed = (seed as u64 ^ 0x9e37_79b9).wrapping_mul(0xff51_afd7_ed55_8ccd);
    ((mixed ^ (mixed >> 33)) % 10_000) as f64 / 10_000.0
}

pub fn sky(sketch: &mut Sketch, position: f64, clock: f64, fade: &Fade, colours: &Colours) {
    const BANDS: usize = 80;
    // Lower than the horizon, for when a hill goes down
    let tall = HORIZON + 90.0;
    for band in 0..BANDS {
        let part = band as f64 / BANDS as f64;
        let color = mix(colours.sky_top, colours.sky_low, part.powf(0.8));
        sketch.rect(0.0, part * tall, WIDE, tall / BANDS as f64 + 1.0, color);
    }

    let turned = heading(position) * 260.0;
    let stars = fade.number(|region| region.stars);
    if stars > 0.01 {
        for star in 0..90 {
            let x = (chance(star * 3) * WIDE - turned * 0.3).rem_euclid(WIDE);
            let y = chance(star * 3 + 1) * HORIZON * 0.75;
            let size = 1.0 + chance(star * 3 + 2) * 1.6;
            let blink = 0.65 + 0.35 * (clock * 2.0 + star as f64).sin();
            sketch.rect(x, y, size, size, clear(rgb(0xffffff), stars * blink));
        }
    }

    // The sun, with the bars of a sunset
    let (x, y, radius) = (400.0 - turned * 0.35, HORIZON - 78.0, 82.0);
    for ring in 1..=4 {
        let wider = radius + f64::from(ring) * 13.0;
        disc(sketch, x, y, wider, clear(colours.sun, 0.055));
    }
    disc_of(sketch, x, y, radius, |down| {
        let bar = (down - 0.52) * 14.0;
        let hidden = stars < 0.5 && down > 0.52 && bar.fract() < 0.16 + (down - 0.52) * 0.8;
        (!hidden).then(|| mix(colours.sun, colours.sun_low, down))
    });

    ridge(sketch, turned * 0.6, 92.0, 0.011, colours.far);
    ridge(sketch, turned, 52.0, 0.019, colours.near);
}

/// A line of mountains, as high as `tall` at the most.
fn ridge(sketch: &mut Sketch, turned: f64, tall: f64, often: f64, color: Vec4) {
    const STEP: f64 = 16.0;
    let height = |place: f64| {
        let waves = (place * often).sin() * 0.45
            + (place * often * 2.3 + 1.7).sin() * 0.3
            + (place * often * 5.1 + 0.4).sin() * 0.12;
        HORIZON - tall * (0.55 + waves * 0.5)
    };
    let mut place = (turned / STEP).floor() * STEP;
    while place < turned + WIDE + STEP {
        let (from, to) = (place - turned, place + STEP - turned);
        let floor = HORIZON + 90.0;
        let top = (height(place), height(place + STEP));
        // One pixel over the next, so that no line is seen between them
        sketch.quad(
            [
                (from, top.0),
                (to + 1.0, top.1),
                (to + 1.0, floor),
                (from, floor),
            ],
            color,
        );
        place += STEP;
    }
}

/// What grows beside the road, `seed` making each one a little different.
pub fn growth(
    sketch: &mut Sketch,
    kind: Growth,
    spot: Spot,
    seed: usize,
    haze_color: Vec4,
    haze: f64,
) {
    let size = spot.scale * (1_000.0 + chance(seed) * 700.0);
    if size < 2.0 || spot.x < -size || spot.x > WIDE + size {
        return;
    }
    let tone = |hex: u32| mix(rgb(hex), haze_color, haze);
    let (x, y) = (spot.x, spot.y);
    let mut shape = |points: [(f64, f64); 4], color: Vec4| {
        sketch.quad(points.map(|(a, b)| (x + a * size, y - b * size)), color);
    };
    match kind {
        Growth::Palm => {
            let lean = 0.10 + chance(seed + 1) * 0.10;
            let trunk = tone(0x5b3a3f);
            shape(
                [
                    (lean * 0.4 - 0.022, 0.5),
                    (lean * 0.4 + 0.022, 0.5),
                    (0.035, 0.0),
                    (-0.035, 0.0),
                ],
                trunk,
            );
            shape(
                [
                    (lean - 0.017, 1.0),
                    (lean + 0.017, 1.0),
                    (lean * 0.4 + 0.022, 0.5),
                    (lean * 0.4 - 0.022, 0.5),
                ],
                trunk,
            );
            for leaf in 0..9 {
                let angle = f64::from(leaf) / 8.0 * 3.7 - 0.28;
                let (out, up) = (angle.cos() * 0.42, angle.sin() * 0.20);
                // Each leaf goes out and then hangs, thinner to its end
                let at = |part: f64| {
                    let hang = 0.24 * part * part;
                    (lean + out * part, 1.0 + up * part - hang)
                };
                let thick = |part: f64| 0.052 * (1.0 - part) + 0.005;
                let color = tone(if leaf % 2 == 0 { 0x1d7a55 } else { 0x2a9a68 });
                for part in [0.0, 0.33, 0.66] {
                    let end = part + 0.34;
                    let ((x0, y0), (x1, y1)) = (at(part), at(end));
                    let (from, to) = (thick(part), thick(end));
                    shape(
                        [
                            (x0, y0 + from),
                            (x1, y1 + to),
                            (x1, y1 - to),
                            (x0, y0 - from),
                        ],
                        color,
                    );
                }
            }
        }
        Growth::Pine => {
            shape(
                [(-0.03, 0.16), (0.03, 0.16), (0.03, 0.0), (-0.03, 0.0)],
                tone(0x4c3a34),
            );
            for level in 0..4 {
                let level = f64::from(level);
                let (low, half) = (0.12 + level * 0.19, 0.30 - level * 0.058);
                let green = tone(0x1e5148);
                shape(
                    [(0.0, low + 0.36), (half, low), (-half, low), (-half, low)],
                    green,
                );
                let (up, part) = (low + 0.36, 0.52);
                let snow = tone(0xf4f9ff);
                shape(
                    [
                        (0.0, up),
                        (half * part, up - 0.36 * part),
                        (-half * part * 0.4, up - 0.36 * part * 0.8),
                        (-half * part, up - 0.36 * part),
                    ],
                    snow,
                );
            }
        }
        Growth::Cactus => {
            let (body, lit) = (tone(0x2f7d4f), tone(0x47a06a));
            let high = 0.62 + chance(seed + 2) * 0.2;
            let mut arm = |a: f64, b: f64, low: f64, top: f64| {
                shape([(a, top), (b, top), (b, low), (a, low)], body);
                shape(
                    [
                        (a + (b - a) * 0.15, top),
                        (a + (b - a) * 0.35, top),
                        (a + (b - a) * 0.35, low),
                        (a + (b - a) * 0.15, low),
                    ],
                    lit,
                );
            };
            arm(-0.06, 0.06, 0.0, high);
            arm(-0.22, -0.06, 0.26, 0.34);
            arm(-0.22, -0.14, 0.26, 0.52);
            arm(0.06, 0.20, 0.36, 0.44);
            arm(0.13, 0.20, 0.36, 0.62);
        }
        Growth::Tower => {
            let half = 0.20 + chance(seed + 3) * 0.12;
            let high = 0.9 + chance(seed + 4) * 1.1;
            shape(
                [(-half, high), (half, high), (half, 0.0), (-half, 0.0)],
                tone(0x0d1030),
            );
            let neon = tone([0x00d1ff, 0xff3df2, 0xffd166][seed % 3]);
            shape(
                [
                    (-half, high + 0.02),
                    (half, high + 0.02),
                    (half, high - 0.012),
                    (-half, high - 0.012),
                ],
                neon,
            );
            // Windows, when it is near enough for them to be seen
            if size > 26.0 {
                for window in 0..24_usize {
                    if chance(seed + window * 7) > 0.45 {
                        let left = -half * 0.8 + (window % 4) as f64 * half * 0.44;
                        let top = high - 0.10 - (window / 4) as f64 * high * 0.15;
                        let warm = tone(if window % 3 == 0 { 0xffe6a3 } else { 0x7fd8ff });
                        shape(
                            [
                                (left, top),
                                (left + half * 0.26, top),
                                (left + half * 0.26, top - 0.055),
                                (left, top - 0.055),
                            ],
                            warm,
                        );
                    }
                }
            }
        }
    }
}

/// The arch over the road where a region ends, or the race.
pub fn arch(sketch: &mut Sketch, left: Spot, right: Spot, finish: bool) {
    let tall = left.scale * 1_450.0;
    let thick = (left.scale * 90.0).max(1.0);
    let (top, deep) = (left.y - tall, left.scale * 330.0);
    let post = rgb(0xe9ecf5);
    for side in [left, right] {
        sketch.rect(side.x - thick / 2.0, top, thick, side.y - top, post);
    }
    let wide = right.x - left.x;
    let board = if finish { rgb(0xffffff) } else { rgb(0xff3d7f) };
    sketch.rect(left.x, top, wide, deep, board);
    if finish {
        let square = wide / 16.0;
        for column in 0..16 {
            for row in 0..2 {
                if (column + row) % 2 == 0 {
                    let x = left.x + f64::from(column) * square;
                    let y = top + f64::from(row) * deep / 2.0;
                    sketch.rect(x, y, square, deep / 2.0, rgb(0x111522));
                }
            }
        }
    } else {
        sketch.rect(left.x, top + deep * 0.40, wide, deep * 0.2, rgb(0xffffff));
    }
}

/// Snow that comes to meet the car, faster when it is faster.
pub fn snow(sketch: &mut Sketch, race: &Race, clock: f64, much: f64) {
    if much < 0.01 {
        return;
    }
    let pace = race.speed / TOP_SPEED;
    for flake in 0..130 {
        let depth = 0.35 + chance(flake * 5) * 0.65;
        let fall = 70.0 + 210.0 * pace;
        let y = (chance(flake * 5 + 1) * 640.0 + clock * fall * depth).rem_euclid(640.0) - 20.0;
        let away = (chance(flake * 5 + 2) - 0.5) * WIDE;
        // Lower flakes are nearer: they open to the sides
        let open = 1.0 + (y / 600.0) * pace * 0.9;
        let x = 400.0 + away * open - race.drift * 25.0 + (clock + flake as f64).sin() * 8.0;
        let size = 1.5 + depth * 3.0;
        sketch.rect(x, y, size, size, clear(rgb(0xffffff), much * depth * 0.9));
    }
}
