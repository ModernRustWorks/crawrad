//! Generator and wizard options for the built-in Road Racer game template.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crawrad_codegen::{Arquivo, Dono};
use crawrad_game::{Entity, Flow, Key, Rect, Scene, Transition, Trigger, Visual};
use crawrad_note::note;

use crate::project_template::families_of_template;
use crate::template_options::{Answers, OptionChoice, TemplateOption};

const TRAFFIC_CHOICES: &[OptionChoice] = &[
    OptionChoice {
        value: "light",
        label: "Light: a car every few seconds",
    },
    OptionChoice {
        value: "normal",
        label: "Normal",
    },
    OptionChoice {
        value: "heavy",
        label: "Heavy: weave through it",
    },
];

const START_TIME_CHOICES: &[OptionChoice] = &[
    OptionChoice {
        value: "60",
        label: "60 seconds",
    },
    OptionChoice {
        value: "90",
        label: "90 seconds",
    },
    OptionChoice {
        value: "120",
        label: "120 seconds",
    },
];

/// Wizard options for the built-in `game_racer` template.
pub(crate) const RACER_OPTIONS: &[TemplateOption] = &[
    TemplateOption {
        id: "traffic",
        label: "Traffic",
        question: "How busy is the road?",
        teaches: "The traffic is a Vec of cars in State. Each frame they move forward, the ones you passed are dropped, and new ones are added far ahead. This choice is just how often a new one appears.",
        choices: TRAFFIC_CHOICES,
        default: "normal",
    },
    TemplateOption {
        id: "start_time",
        label: "Time",
        question: "How many seconds on the clock at the start?",
        teaches: "The clock is a number in State that OnUpdate lowers by ctx.dt every frame. Each checkpoint adds seconds; when it reaches zero, the transition \"If time_up\" leaves Driving for Finish.",
        choices: START_TIME_CHOICES,
        default: "60",
    },
];

fn traffic_gap(answers: &Answers) -> f64 {
    match answers.get("traffic").map(String::as_str) {
        Some("light") => 2.6,
        Some("heavy") => 0.9,
        _ => 1.6,
    }
}

fn start_time_seconds(answers: &Answers) -> u32 {
    answers
        .get("start_time")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(60)
}

/// Builds the `.crawflow` scene graph for Road Racer from resolved `answers`.
#[note("racer-template-racer-flow")]
pub fn racer_flow(answers: &Answers) -> Flow {
    let start_time = start_time_seconds(answers);

    Flow {
        version: 1,
        start: "Title".into(),
        scenes: vec![
            Scene {
                name: "Title".into(),
                entities: vec![
                    Entity {
                        name: "title".into(),
                        rect: Rect {
                            x: 230.0,
                            y: 200.0,
                            w: 340.0,
                            h: 70.0,
                        },
                        visual: Visual::Text {
                            text: "DUSK DRIVE".into(),
                            size: 64.0,
                            color: "#ffd1e8".into(),
                        },
                        collides: false,
                    },
                    Entity {
                        name: "prompt".into(),
                        rect: Rect {
                            x: 170.0,
                            y: 320.0,
                            w: 480.0,
                            h: 30.0,
                        },
                        visual: Visual::Text {
                            text: "Space to drive · ←/→ steer · ↑ faster · ↓ brake".into(),
                            size: 20.0,
                            color: "#c8b6ff".into(),
                        },
                        collides: false,
                    },
                    Entity {
                        name: "hint".into(),
                        rect: Rect {
                            x: 300.0,
                            y: 360.0,
                            w: 220.0,
                            h: 28.0,
                        },
                        visual: Visual::Text {
                            text: "Checkpoints add time".into(),
                            size: 18.0,
                            color: "#8fd3ff".into(),
                        },
                        collides: false,
                    },
                ],
                ..Default::default()
            },
            Scene {
                name: "Driving".into(),
                entities: vec![
                    Entity {
                        name: "speed".into(),
                        rect: Rect {
                            x: 20.0,
                            y: 20.0,
                            w: 140.0,
                            h: 30.0,
                        },
                        visual: Visual::Text {
                            text: "0 km/h".into(),
                            size: 22.0,
                            color: "#ffffff".into(),
                        },
                        collides: false,
                    },
                    Entity {
                        name: "clock".into(),
                        rect: Rect {
                            x: 370.0,
                            y: 16.0,
                            w: 80.0,
                            h: 36.0,
                        },
                        visual: Visual::Text {
                            text: format!("{start_time}"),
                            size: 28.0,
                            color: "#ffd166".into(),
                        },
                        collides: false,
                    },
                    Entity {
                        name: "distance".into(),
                        rect: Rect {
                            x: 650.0,
                            y: 20.0,
                            w: 130.0,
                            h: 30.0,
                        },
                        visual: Visual::Text {
                            text: "0.0 km".into(),
                            size: 22.0,
                            color: "#ffffff".into(),
                        },
                        collides: false,
                    },
                    Entity {
                        name: "notice".into(),
                        rect: Rect {
                            x: 300.0,
                            y: 90.0,
                            w: 240.0,
                            h: 34.0,
                        },
                        visual: Visual::Text {
                            text: String::new(),
                            size: 26.0,
                            color: "#8fd3ff".into(),
                        },
                        collides: false,
                    },
                ],
                on_enter: Some("driving_enter".into()),
                on_update: Some("driving_update".into()),
                ..Default::default()
            },
            Scene {
                name: "Finish".into(),
                entities: vec![
                    Entity {
                        name: "banner".into(),
                        rect: Rect {
                            x: 250.0,
                            y: 230.0,
                            w: 300.0,
                            h: 52.0,
                        },
                        visual: Visual::Text {
                            text: "Time up".into(),
                            size: 44.0,
                            color: "#ffd1e8".into(),
                        },
                        collides: false,
                    },
                    Entity {
                        name: "result".into(),
                        rect: Rect {
                            x: 250.0,
                            y: 300.0,
                            w: 320.0,
                            h: 32.0,
                        },
                        visual: Visual::Text {
                            text: String::new(),
                            size: 24.0,
                            color: "#ffffff".into(),
                        },
                        collides: false,
                    },
                ],
                on_enter: Some("finish_enter".into()),
                ..Default::default()
            },
        ],
        transitions: vec![
            Transition {
                from: "Title".into(),
                to: "Driving".into(),
                trigger: Trigger::Key(Key::Space),
            },
            Transition {
                from: "Driving".into(),
                to: "Finish".into(),
                trigger: Trigger::Condition("time_up".into()),
            },
            Transition {
                from: "Finish".into(),
                to: "Title".into(),
                trigger: Trigger::Key(Key::Enter),
            },
            Transition {
                from: "Finish".into(),
                to: "Title".into(),
                trigger: Trigger::Timer(5.0),
            },
        ],
    }
}

/// Generates `src/game/driving.rs` for Road Racer from resolved `answers`.
#[note("racer-template-racer-driving-rs")]
pub fn racer_driving_rs(answers: &Answers) -> String {
    let start_time = start_time_seconds(answers);
    let gap = traffic_gap(answers);

    let mut out = String::new();
    out.push_str("use super::flow::*;\n");
    out.push_str("use super::state::{Car, State};\n");
    out.push_str("use crawrad_runtime_makepad::game::*;\n\n");
    let _ = writeln!(out, "const START_TIME: f64 = {start_time}.0;");
    let _ = writeln!(out, "const TRAFFIC_GAP: f64 = {gap:.1};\n");

    out.push_str(
        r##"const SEGMENT: f64 = 200.0;
const DRAW: usize = 70;
const ROAD_HALF: f64 = 1000.0;
const CAMERA_HEIGHT: f64 = 1000.0;
const CAMERA_DEPTH: f64 = 0.84;
const HORIZON: f64 = 300.0;
const PROJ_K: f64 = 72.0;
// How much a curve bends the road sideways at each segment, in road units.
const BEND: f64 = 40.0;
// How far ahead of the camera the player's car is: where bumps happen.
const PLAYER_Z: f64 = 240.0;

const MAX_SPEED: f64 = 12000.0;
const ACCEL: f64 = 4800.0;
const BRAKE: f64 = 8000.0;
const DECEL: f64 = 2400.0;
const STEER: f64 = 1.8;
const CENTRIFUGAL: f64 = 0.6;
const UNITS_PER_KM: f64 = 144000.0;
// Every 2 km: at full speed, 24 seconds of road for 20 more on the clock.
const CHECKPOINT: f64 = 2.0 * UNITS_PER_KM;
const CHECKPOINT_BONUS: f64 = 20.0;

const RUMBLE: [&str; 2] = ["#ff4f8b", "#f6f6f6"];
const LANE_COLOR: &str = "#ffd166";
const CAR_BODY: &str = "#ff4f8b";
const CAR_CABIN: &str = "#2b1055";
const CAR_LIGHT: &str = "#ffd166";
const TRAFFIC_COLORS: [&str; 3] = ["#8fd3ff", "#ffd166", "#b8f2a0"];

/// A stretch of road between two checkpoints: its colours, weather and grip.
struct Region {
    name: &'static str,
    sky: [&'static str; 2],
    sun: [&'static str; 2],
    mountains: [&'static str; 2],
    ground: [&'static str; 2],
    road: [&'static str; 2],
    /// How fast the car obeys the wheel: low is slippery.
    grip: f64,
    snow: f64,
    stars: f64,
}

// Add a region here and the road goes through it: the list starts over at the end.
const REGIONS: [Region; 4] = [
    Region {
        name: "Dusk valley",
        sky: ["#2b1055", "#ff7eb3"],
        sun: ["#ffd166", "#ff8c42"],
        mountains: ["#3d2462", "#4a2c7a"],
        ground: ["#1d5c4a", "#1a5244"],
        road: ["#3a3550", "#34304a"],
        grip: 12.0,
        snow: 0.0,
        stars: 0.0,
    },
    Region {
        name: "Frozen pass",
        sky: ["#5b7fa6", "#dcebf5"],
        sun: ["#ffffff", "#e8f1f8"],
        mountains: ["#8fa9c4", "#b9cde0"],
        ground: ["#eef5fa", "#dde9f2"],
        road: ["#8d9db0", "#8595a8"],
        grip: 1.6,
        snow: 1.0,
        stars: 0.0,
    },
    Region {
        name: "Desert dawn",
        sky: ["#3f6fb5", "#ffc98a"],
        sun: ["#fff1c1", "#ffb057"],
        mountains: ["#a2543c", "#c06a45"],
        ground: ["#d9a066", "#cf955b"],
        road: ["#5b4a4a", "#544444"],
        grip: 8.0,
        snow: 0.0,
        stars: 0.0,
    },
    Region {
        name: "Neon night",
        sky: ["#05060f", "#1b1464"],
        sun: ["#f4f6ff", "#c9d2ff"],
        mountains: ["#0d1033", "#141a4d"],
        ground: ["#0b2b3a", "#092431"],
        road: ["#1c1c2e", "#181827"],
        grip: 12.0,
        snow: 0.0,
        stars: 1.0,
    },
];

/// One projected line of the road: where it is on the screen and how wide.
struct Row {
    index: usize,
    bend: f64,
    x: f64,
    y: f64,
    half_w: f64,
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn mix(a: &str, b: &str, t: f64) -> Vec4 {
    let (a, b, t) = (parse_hex_color(a), parse_hex_color(b), t as f32);
    Vec4 {
        x: a.x + (b.x - a.x) * t,
        y: a.y + (b.y - a.y) * t,
        z: a.z + (b.z - a.z) * t,
        w: 1.0,
    }
}

/// The region at `position`, the next one, and how far the change has gone (0 to 1).
fn region_at(position: f64) -> (&'static Region, &'static Region, f64) {
    let at = position / CHECKPOINT;
    let index = at as usize;
    // The last stretch of a region fades into the next.
    let fade = ((at.fract() - 0.85) / 0.15).clamp(0.0, 1.0);
    let region = |i: usize| &REGIONS[i % REGIONS.len()];
    (region(index), region(index + 1), fade)
}

// A gentle curve from two sines of the distance: the same road every time.
fn curve_at(z: f64) -> f64 {
    (z * 0.00017).sin() * 0.35 + (z * 0.00043).sin() * 0.25
}

/// The next random number, from 0 to 1.
fn next_rand(seed: &mut u64) -> f64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*seed >> 32) as f64 / u32::MAX as f64
}

fn set_text(entity: &mut Entity, value: String) {
    if let Look::Text { text, .. } = &mut entity.look {
        *text = value;
    }
}

/// The trapezoid between a near line and a far one, `part` of the road wide.
fn strip(near: &Row, far: &Row, part: f64) -> [(f64, f64); 4] {
    // Overlap hides the seam between two segments; the road starts a little
    // above its border, or a line of the border would show across it.
    let y = near.y + 1.0;
    let top = if part > 1.0 { far.y } else { far.y - 1.0 };
    [
        (far.x - far.half_w * part, top),
        (far.x + far.half_w * part, top),
        (near.x + near.half_w * part, y),
        (near.x - near.half_w * part, y),
    ]
}

fn draw_peak(world: &mut World, x0: f64, x1: f64, top: f64, color: Vec4) {
    // A triangle is a quad with two equal corners.
    let peak = ((x0 + x1) * 0.5, top);
    world
        .sketch
        .quad([(x0, HORIZON), peak, peak, (x1, HORIZON)], color);
}

fn draw_sky(world: &mut World, state: &State) {
    let (from, to, fade) = region_at(state.position);
    let top = |band: f64| mix(from.sky[0], from.sky[1], band);
    let next = |band: f64| mix(to.sky[0], to.sky[1], band);
    for i in 0..12 {
        let band = i as f64 / 11.0;
        let (a, b, t) = (top(band), next(band), fade as f32);
        let color = Vec4 {
            x: a.x + (b.x - a.x) * t,
            y: a.y + (b.y - a.y) * t,
            z: a.z + (b.z - a.z) * t,
            w: 1.0,
        };
        world.sketch.rect(0.0, i as f64 * 25.0, 800.0, 26.0, color);
    }

    let white = parse_hex_color("#ffffff");
    let stars = (lerp(from.stars, to.stars, fade) * 60.0) as usize;
    for i in 0..stars {
        let (x, y) = ((i * 137 % 800) as f64, (i * 61 % 230) as f64);
        world.sketch.rect(x, y, 2.0, 2.0, white);
    }

    // The sun: strips of different widths, with gaps toward the bottom.
    let widths = [54.0, 84.0, 104.0, 114.0, 114.0, 104.0, 84.0, 54.0];
    for (i, w) in widths.iter().enumerate() {
        let gap = if i >= 4 { 2.0 } else { 0.0 };
        let part = if i < 4 { 0 } else { 1 };
        let color = mix(from.sun[part], to.sun[part], fade);
        let y = 175.0 + i as f64 * 11.0;
        world.sketch.rect(400.0 - w * 0.5, y, *w, 11.0 - gap, color);
    }

    let far = mix(from.mountains[0], to.mountains[0], fade);
    for (x0, x1, top) in [
        (-20.0, 210.0, 110.0),
        (160.0, 290.0, 195.0),
        (510.0, 640.0, 200.0),
        (650.0, 830.0, 170.0),
    ] {
        draw_peak(world, x0, x1, top, far);
    }
    let near = mix(from.mountains[1], to.mountains[1], fade);
    for (x0, x1, top) in [
        (40.0, 240.0, 240.0),
        (230.0, 400.0, 262.0),
        (410.0, 600.0, 258.0),
        (590.0, 810.0, 238.0),
    ] {
        draw_peak(world, x0, x1, top, near);
    }
}

fn draw_road(world: &mut World, state: &State) -> Vec<Row> {
    // Projection: the farther a point is, the smaller `scale`, so it goes up
    // toward the horizon and the road gets narrower.
    let base = (state.position / SEGMENT) as usize;
    let mut rows = Vec::with_capacity(DRAW);
    // The part of the first segment already driven is taken off, so curves
    // slide smoothly instead of jumping at every segment.
    let driven = (state.position / SEGMENT).fract();
    let mut turn = -curve_at(base as f64 * SEGMENT) * BEND * driven;
    let mut next_bend = 0.0;
    for index in base..base + DRAW {
        let z = index as f64 * SEGMENT;
        let bend = next_bend;
        next_bend += turn;
        turn += curve_at(z) * BEND;
        let ahead = z - state.position;
        if ahead > 1.0 {
            let scale = CAMERA_DEPTH / ahead * PROJ_K;
            rows.push(Row {
                index,
                bend,
                x: 400.0 + scale * (bend - state.player_x * ROAD_HALF),
                y: HORIZON + scale * CAMERA_HEIGHT,
                half_w: scale * ROAD_HALF,
            });
        }
    }

    let (from, to, fade) = region_at(state.position);
    let ground = [0, 1].map(|i| mix(from.ground[i], to.ground[i], fade));
    let road = [0, 1].map(|i| mix(from.road[i], to.road[i], fade));
    world.sketch.rect(0.0, HORIZON, 800.0, 300.0, ground[0]);

    // From far to near, so each piece covers the ones behind it.
    for pair in rows.windows(2).rev() {
        let (near, far) = (&pair[0], &pair[1]);
        let stripe = near.index / 2 % 2;
        let height = near.y - far.y + 1.0;
        world.sketch.rect(0.0, far.y, 800.0, height, ground[stripe]);
        let rumble = parse_hex_color(RUMBLE[stripe]);
        world.sketch.quad(strip(near, far, 1.12), rumble);
        world.sketch.quad(strip(near, far, 1.0), road[stripe]);
        if stripe == 0 {
            world
                .sketch
                .quad(strip(near, far, 0.03), parse_hex_color(LANE_COLOR));
        }
    }
    rows
}

/// Draws the cars at a distance inside `span`, from far to near.
fn draw_traffic(world: &mut World, state: &State, rows: &[Row], span: std::ops::Range<f64>) {
    let in_span = |car: &&Car| span.contains(&(car.z - state.position));
    let mut cars: Vec<&Car> = state.cars.iter().filter(in_span).collect();
    cars.sort_by(|a, b| b.z.total_cmp(&a.z));

    for car in cars {
        // The bend of the road where the car is, between two segments.
        let segment = car.z / SEGMENT;
        let bend_of = |index: usize| rows.iter().find(|r| r.index == index).map(|r| r.bend);
        let here = bend_of(segment as usize).unwrap_or(0.0);
        let next = bend_of(segment as usize + 1).unwrap_or(here);
        let bend = lerp(here, next, segment.fract());

        let scale = CAMERA_DEPTH / (car.z - state.position) * PROJ_K;
        let half_w = scale * ROAD_HALF;
        let x = 400.0 + scale * bend + (car.lane - state.player_x) * half_w;
        let y = HORIZON + scale * CAMERA_HEIGHT;
        let (w, h) = ((half_w * 0.44).max(4.0), (half_w * 0.2).max(3.0));

        let body = parse_hex_color(TRAFFIC_COLORS[car.color % TRAFFIC_COLORS.len()]);
        let cabin = parse_hex_color(CAR_CABIN);
        let light = parse_hex_color(CAR_BODY);
        world
            .sketch
            .rect(x - w * 0.34, y - h * 1.6, w * 0.68, h * 0.7, cabin);
        world.sketch.rect(x - w * 0.5, y - h, w, h, body);
        world
            .sketch
            .rect(x - w * 0.44, y - h * 0.7, w * 0.16, h * 0.25, light);
        world
            .sketch
            .rect(x + w * 0.28, y - h * 0.7, w * 0.16, h * 0.25, light);
    }
}

fn draw_player_car(world: &mut World, steer: f64) {
    let lean = steer * 6.0;
    let body = parse_hex_color(CAR_BODY);
    let cabin = parse_hex_color(CAR_CABIN);
    let light = parse_hex_color(CAR_LIGHT);
    let trapezoid = |top: f64, bottom: f64, y0: f64, y1: f64, shift: f64| {
        [
            (400.0 - top + shift, y0),
            (400.0 + top + shift, y0),
            (400.0 + bottom, y1),
            (400.0 - bottom, y1),
        ]
    };
    world
        .sketch
        .quad(trapezoid(46.0, 56.0, 514.0, 558.0, lean), body);
    world
        .sketch
        .quad(trapezoid(28.0, 38.0, 496.0, 518.0, lean), cabin);
    world.sketch.rect(354.0, 534.0, 18.0, 10.0, light);
    world.sketch.rect(428.0, 534.0, 18.0, 10.0, light);
}

fn draw_snow(world: &mut World, state: &State) {
    let (from, to, fade) = region_at(state.position);
    let flakes = (lerp(from.snow, to.snow, fade) * 90.0) as usize;
    let time = world.time_in_scene;
    let color = parse_hex_color("#ffffff");
    for i in 0..flakes {
        // Every flake has its own place and speed, worked out from its number.
        let x = (i as f64 * 137.0 + time * 30.0) % 800.0;
        let y = (i as f64 * 71.0 + time * (140.0 + (i % 5) as f64 * 40.0)) % 600.0;
        let size = 2.0 + (i % 3) as f64;
        world.sketch.rect(x, y, size, size, color);
    }
}

fn drive(state: &mut State, ctx: &Ctx) {
    let faster = ctx.down(Key::Up) || ctx.down(Key::W);
    let brake = ctx.down(Key::Down) || ctx.down(Key::S);
    let left = ctx.down(Key::Left) || ctx.down(Key::A);
    let right = ctx.down(Key::Right) || ctx.down(Key::D);

    let push = if faster {
        ACCEL
    } else if brake {
        -BRAKE
    } else {
        -DECEL
    };
    // Off the road the car is slow.
    let off_road = state.player_x.abs() > 1.0;
    let limit = if off_road {
        MAX_SPEED * 0.35
    } else {
        MAX_SPEED
    };
    state.speed = (state.speed + push * ctx.dt).clamp(0.0, limit);

    // The wheel asks for a sideways speed; grip says how soon the car obeys.
    let ratio = state.speed / MAX_SPEED;
    state.steer = (right as i32 - left as i32) as f64;
    let wanted = state.steer * STEER * ratio.max(0.25);
    let (from, to, fade) = region_at(state.position);
    let grip = lerp(from.grip, to.grip, fade);
    state.drift += (wanted - state.drift) * (grip * ctx.dt).min(1.0);

    // A curve pushes the car to the outside.
    let outward = curve_at(state.position) * ratio * CENTRIFUGAL;
    state.player_x = (state.player_x + (state.drift - outward) * ctx.dt).clamp(-1.2, 1.2);
    state.position += state.speed * ctx.dt;
}

fn update_traffic(state: &mut State, ctx: &Ctx) {
    // Every car moves, and the ones left behind leave the list.
    for car in &mut state.cars {
        car.z += car.speed * ctx.dt;
    }
    let behind = state.position;
    state.cars.retain(|car| car.z > behind);

    state.spawn_timer += ctx.dt;
    if state.spawn_timer >= TRAFFIC_GAP {
        state.spawn_timer -= TRAFFIC_GAP;
        // One side of the road, then the other, never at the same spot.
        state.side = if state.side > 0.0 { -1.0 } else { 1.0 };
        let lane = state.side * (0.2 + next_rand(&mut state.seed) * 0.55);
        let speed = MAX_SPEED * (0.4 + next_rand(&mut state.seed) * 0.3);
        let color = (next_rand(&mut state.seed) * 3.0) as usize;
        let z = state.position + DRAW as f64 * SEGMENT * 0.9;
        state.cars.push(Car {
            z,
            lane,
            speed,
            color,
        });
    }
}

fn say(world: &mut World, state: &mut State, message: String, seconds: f64) {
    set_text(&mut world.driving.notice, message);
    state.notice_timer = seconds;
}

pub fn driving_enter(world: &mut World, state: &mut State, _ctx: &Ctx) {
    *state = State {
        time_left: START_TIME,
        next_checkpoint: CHECKPOINT,
        seed: 0x5eed_1234,
        ..State::default()
    };
    say(world, state, REGIONS[0].name.to_string(), 2.0);
}

pub fn driving_update(world: &mut World, state: &mut State, ctx: &Ctx) {
    drive(state, ctx);
    update_traffic(state, ctx);

    // Touching a car costs speed and sends it ahead.
    let (position, player_x) = (state.position, state.player_x);
    let touched = state.cars.iter_mut().find(|car| {
        (car.z - position - PLAYER_Z).abs() < 80.0 && (car.lane - player_x).abs() < 0.4
    });
    if let Some(car) = touched {
        car.z = position + PLAYER_Z + SEGMENT;
        state.speed *= 0.3;
        say(world, state, "Bump!".to_string(), 1.0);
    }

    // The clock runs down; a checkpoint adds time and opens the next region.
    state.time_left = (state.time_left - ctx.dt).max(0.0);
    if state.position >= state.next_checkpoint {
        state.next_checkpoint += CHECKPOINT;
        state.time_left += CHECKPOINT_BONUS;
        let name = region_at(state.position).0.name;
        say(world, state, format!("{name}  +{CHECKPOINT_BONUS} s"), 2.0);
    }
    if state.notice_timer > 0.0 {
        state.notice_timer -= ctx.dt;
        if state.notice_timer <= 0.0 {
            set_text(&mut world.driving.notice, String::new());
        }
    }

    // The sketch starts empty every frame: draw from the back to the front.
    draw_sky(world, state);
    let rows = draw_road(world, state);
    draw_traffic(world, state, &rows, PLAYER_Z..DRAW as f64 * SEGMENT);
    draw_player_car(world, state.steer);
    draw_traffic(world, state, &rows, 80.0..PLAYER_Z);
    draw_snow(world, state);

    let speed = (state.speed / 40.0).round();
    set_text(&mut world.driving.speed, format!("{speed} km/h"));
    let seconds = state.time_left.ceil();
    set_text(&mut world.driving.clock, format!("{seconds}"));
    let km = state.position / UNITS_PER_KM;
    set_text(&mut world.driving.distance, format!("{km:.1} km"));
}

pub fn time_up(_world: &World, state: &State, _ctx: &Ctx) -> bool {
    state.time_left <= 0.0
}

// crawrad:handlers
"##,
    );

    out
}

/// Generates `src/game/finish.rs` for Road Racer.
#[note("racer-template-racer-finish-rs")]
pub fn racer_finish_rs(_answers: &Answers) -> String {
    r##"use super::flow::*;
use super::state::State;
use crawrad_runtime_makepad::game::*;

const UNITS_PER_KM: f64 = 144000.0;

pub fn finish_enter(world: &mut World, state: &mut State, _ctx: &Ctx) {
    if let Look::Text { text, .. } = &mut world.finish.result.look {
        let km = state.position / UNITS_PER_KM;
        *text = format!("You drove {km:.1} km");
    }
}

// crawrad:handlers
"##
    .to_string()
}

/// Returns `src/game/state.rs` for the Road Racer template.
#[note("racer-template-racer-state-rs")]
pub fn racer_state_rs() -> String {
    r"/// A car in the traffic: how far down the road, where across it, how fast.
#[derive(Clone, Copy, Debug, Default)]
pub struct Car {
    pub z: f64,
    pub lane: f64,
    pub speed: f64,
    pub color: usize,
}

/// Everything the race remembers from one frame to the next.
#[derive(Default)]
pub struct State {
    pub position: f64,
    pub speed: f64,
    pub player_x: f64,
    pub steer: f64,
    pub drift: f64,
    pub time_left: f64,
    pub next_checkpoint: f64,
    pub spawn_timer: f64,
    pub side: f64,
    pub notice_timer: f64,
    pub seed: u64,
    pub cars: Vec<Car>,
}
"
    .to_string()
}

fn replace_or_push_user_file(files: &mut Vec<Arquivo>, rel_path: &str, contents: String) {
    let path = PathBuf::from(rel_path);
    if let Some(existing) = files.iter_mut().find(|f| f.caminho == path) {
        existing.conteudo = contents;
    } else {
        files.push(Arquivo {
            caminho: path,
            conteudo: contents,
            dono: Dono::Usuario,
            adicoes: Vec::new(),
        });
    }
}

pub(crate) fn write_racer_template(
    folder: &Path,
    name: &str,
    manifest: &dyn Fn(crawrad_codegen::AlvoGerador, bool, bool) -> String,
    answers: &Answers,
) -> Result<(), String> {
    let mut toml = manifest(crawrad_codegen::AlvoGerador::Makepad, true, false);
    toml.push_str(&crate::platforms::manifest_block(families_of_template(
        "game_racer",
    )));
    std::fs::write(folder.join("Cargo.toml"), toml)
        .map_err(|e| format!("Failed to write Cargo.toml: {e}"))?;

    let flow = racer_flow(answers);
    let flow_json = flow
        .to_json()
        .map_err(|e| format!("Failed to serialize Road Racer .crawflow: {e}"))?;
    std::fs::write(folder.join(format!("{name}.crawflow")), flow_json)
        .map_err(|e| format!("Failed to write {name}.crawflow: {e}"))?;

    let crate_name = name.replace('-', "_");
    let mut files =
        crawrad_game::emit(&flow, &crate_name).map_err(|problems| problems[0].to_string())?;
    replace_or_push_user_file(&mut files, "src/game/driving.rs", racer_driving_rs(answers));
    replace_or_push_user_file(&mut files, "src/game/finish.rs", racer_finish_rs(answers));
    replace_or_push_user_file(&mut files, "src/game/state.rs", racer_state_rs());
    crawrad_codegen::escrever(folder, &files).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
#[path = "test/racer_template/test.rs"]
mod tests;
