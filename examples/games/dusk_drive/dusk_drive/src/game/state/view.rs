//! The race drawn on the screen, from what is farthest to what is nearest.

use crawrad_runtime_makepad::game::Sketch;

use super::art;
use super::race::{CAR_AHEAD, LENGTH, REGION, Race};
use super::regions::{Colours, Fade, REGIONS, clear, index_at, mix, rgb};
use super::road::{Eye, FARTHEST, NEAREST, Spot, bend};
use super::scenery;

const WIDE: f64 = 800.0;
const TALL: f64 = 600.0;
/// Where the wheels of the player's car are, down the screen.
const CAR_Y: f64 = 548.0;

/// Something that stands on the road or beside it.
enum Thing {
    Growth { side: f64, seed: usize },
    Car { lane: f64, look: usize },
    Arch { finish: bool },
}

/// The whole picture of a race.
pub fn draw(sketch: &mut Sketch, race: &Race, clock: f64) {
    let fade = Fade::at(race.position);
    let colours = fade.colours();
    let eye = Eye::behind(race.position, race.x);

    scenery::sky(sketch, race.position, clock, &fade, &colours);
    road(sketch, &eye, &colours);
    things(sketch, &eye, race, &colours);
    player(sketch, race, clock);
    scenery::snow(sketch, race, clock, fade.number(|region| region.snow));
}

fn band(sketch: &mut Sketch, near: Spot, far: Spot, from: f64, to: f64, color: Color) {
    let at = |spot: Spot, side: f64| (spot.x + side * spot.scale * super::road::HALF, spot.y);
    // It goes a little under the next one, or a line would be seen between the two
    let under = |(x, y): (f64, f64)| (x, y + 1.5);
    let near = [under(at(near, to)), under(at(near, from))];
    sketch.quad([at(far, from), at(far, to), near[0], near[1]], color);
}

type Color = crawrad_runtime_makepad::game::Vec4;

fn road(sketch: &mut Sketch, eye: &Eye, colours: &Colours) {
    for (from, to, first) in eye.pieces() {
        let (near, far) = (eye.see(from, 0.0), eye.see(to, 0.0));
        // The other side of a hill is not seen
        if far.y >= near.y {
            continue;
        }
        // Far away everything goes into the colour of the horizon
        let haze = ((from - eye.z) / FARTHEST).powi(2) * 0.75;
        let pick = |two: [Color; 2]| {
            let color = match first {
                Some(true) => two[0],
                Some(false) => two[1],
                None => mix(two[0], two[1], 0.5),
            };
            mix(color, colours.sky_low, haze)
        };
        let ground = pick(colours.ground);
        sketch.rect(0.0, far.y, WIDE, near.y - far.y + 1.5, ground);
        band(sketch, near, far, -1.12, 1.12, pick(colours.border));
        band(sketch, near, far, -1.0, 1.0, pick(colours.road));
        if first != Some(false) {
            let line = clear(mix(colours.line, colours.sky_low, haze), 0.9);
            band(sketch, near, far, -0.018, 0.018, line);
        }
    }
}

fn things(sketch: &mut Sketch, eye: &Eye, race: &Race, colours: &Colours) {
    const EVERY: f64 = 900.0;
    let (from, to) = (eye.z + NEAREST, eye.z + FARTHEST * 0.8);
    let mut all = Vec::new();

    let mut number = (from / EVERY).ceil() as usize;
    while (number as f64) * EVERY < to {
        let z = number as f64 * EVERY;
        // Each one is always the same, wherever it is seen from
        let seed = number.wrapping_mul(2_654_435_761) >> 7;
        let side = if number.is_multiple_of(2) { -1.0 } else { 1.0 };
        let away = 1.45 + (seed % 100) as f64 * 0.014;
        all.push((
            z,
            Thing::Growth {
                side: side * away,
                seed,
            },
        ));
        number += 1;
    }
    for region in 1..=REGIONS.len() {
        let z = region as f64 * REGION;
        let finish = z >= LENGTH;
        all.push((z, Thing::Arch { finish }));
    }
    for car in &race.cars {
        let (lane, look) = (car.lane, car.look);
        all.push((car.z, Thing::Car { lane, look }));
    }
    all.retain(|(z, _)| (from..to).contains(z));
    all.sort_by(|a, b| b.0.total_cmp(&a.0));

    for (z, thing) in all {
        let haze = ((z - eye.z) / FARTHEST).powi(2) * 0.75;
        match thing {
            Thing::Growth { side, seed } => {
                let growth = REGIONS[index_at(z)].growth;
                let spot = eye.see(z, side);
                scenery::growth(sketch, growth, spot, seed, colours.sky_low, haze);
            }
            Thing::Car { lane, look } => {
                let spot = eye.see(z, lane);
                art::car(
                    sketch,
                    spot.x,
                    spot.y,
                    spot.scale * 430.0,
                    art::look(look),
                    0.0,
                    false,
                );
            }
            Thing::Arch { finish } => {
                let (left, right) = (eye.see(z, -1.25), eye.see(z, 1.25));
                scenery::arch(sketch, left, right, finish);
            }
        }
    }
}

fn player(sketch: &mut Sketch, race: &Race, clock: f64) {
    let shaken = race.shake * 9.0 * (clock * 70.0).sin();
    let rough = if race.off_road() && race.speed > 500.0 {
        (clock * 60.0).sin() * 2.5
    } else {
        0.0
    };
    let lean = race.wheel.turn * 0.09 + bend(race.position + CAR_AHEAD) * 0.05;
    let (x, y) = (super::road::MIDDLE + shaken, CAR_Y + rough);
    if race.off_road() && race.speed > 1_500.0 {
        for puff in 0..6 {
            let life = (clock * 3.0 + f64::from(puff) / 6.0).fract();
            let side = if puff % 2 == 0 { -1.0 } else { 1.0 };
            let size = 8.0 + life * 26.0;
            let dust = clear(rgb(0xd9c7ae), 0.35 * (1.0 - life));
            art::disc(
                sketch,
                x + side * (48.0 + life * 30.0),
                y - life * 22.0,
                size,
                dust,
            );
        }
    }
    art::car(sketch, x, y, 128.0, &art::PLAYER, lean, race.wheel.brake);
    debug_assert!(y < TALL);
}
