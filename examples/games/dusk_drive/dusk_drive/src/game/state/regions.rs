//! The four regions the road goes through: their colours, their weather and their grip.

use crawrad_runtime_makepad::game::Vec4;

use super::race::{LENGTH, REGION};

/// What grows, or stands, beside the road.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Growth {
    Palm,
    Pine,
    Cactus,
    Tower,
}

/// The colours of a moment of the road.
#[derive(Clone, Copy, Debug)]
pub struct Colours {
    pub sky_top: Vec4,
    pub sky_low: Vec4,
    pub sun: Vec4,
    pub sun_low: Vec4,
    pub far: Vec4,
    pub near: Vec4,
    pub ground: [Vec4; 2],
    pub road: [Vec4; 2],
    pub border: [Vec4; 2],
    pub line: Vec4,
}

pub struct Region {
    pub name: &'static str,
    pub colours: Colours,
    pub growth: Growth,
    /// How soon the car obeys the wheel: low is slippery.
    pub grip: f64,
    pub snow: f64,
    pub stars: f64,
}

/// A colour from its `0xRRGGBB`.
pub const fn rgb(hex: u32) -> Vec4 {
    Vec4 {
        x: (hex >> 16 & 0xff) as f32 / 255.0,
        y: (hex >> 8 & 0xff) as f32 / 255.0,
        z: (hex & 0xff) as f32 / 255.0,
        w: 1.0,
    }
}

pub fn mix(a: Vec4, b: Vec4, t: f64) -> Vec4 {
    let (from, to) = (1.0 - t as f32, t as f32);
    Vec4 {
        x: a.x * from + b.x * to,
        y: a.y * from + b.y * to,
        z: a.z * from + b.z * to,
        w: a.w * from + b.w * to,
    }
}

/// The same colour, seen through: `1.0` hides what is behind.
pub fn clear(color: Vec4, opacity: f64) -> Vec4 {
    Vec4 {
        w: color.w * opacity as f32,
        ..color
    }
}

pub const REGIONS: [Region; 4] = [
    Region {
        name: "Dusk valley",
        colours: Colours {
            sky_top: rgb(0x2b1055),
            sky_low: rgb(0xff8fb1),
            sun: rgb(0xffe08a),
            sun_low: rgb(0xff7a59),
            far: rgb(0x6d3b7d),
            near: rgb(0x43265f),
            ground: [rgb(0x1f6650), rgb(0x1a5a47)],
            road: [rgb(0x413a5c), rgb(0x3b3454)],
            border: [rgb(0xff4f8b), rgb(0xf6f6f6)],
            line: rgb(0xffd166),
        },
        growth: Growth::Palm,
        grip: 12.0,
        snow: 0.0,
        stars: 0.15,
    },
    Region {
        name: "Frozen pass",
        colours: Colours {
            sky_top: rgb(0x4d6f99),
            sky_low: rgb(0xe3eef6),
            sun: rgb(0xffffff),
            sun_low: rgb(0xdfeaf3),
            far: rgb(0xb4c8dc),
            near: rgb(0x8aa5c1),
            ground: [rgb(0xf2f7fb), rgb(0xe2ecf4)],
            road: [rgb(0x8796aa), rgb(0x7f8ea2)],
            border: [rgb(0x3f7cac), rgb(0xffffff)],
            line: rgb(0xffffff),
        },
        growth: Growth::Pine,
        grip: 3.0,
        snow: 1.0,
        stars: 0.0,
    },
    Region {
        name: "Desert dawn",
        colours: Colours {
            sky_top: rgb(0x3f6fb5),
            sky_low: rgb(0xffd3a1),
            sun: rgb(0xfff1c1),
            sun_low: rgb(0xffb057),
            far: rgb(0xd08a64),
            near: rgb(0xa2543c),
            ground: [rgb(0xe0aa70), rgb(0xd59e63)],
            road: [rgb(0x64504f), rgb(0x5c4948)],
            border: [rgb(0xc8553d), rgb(0xfff3dc)],
            line: rgb(0xfff3dc),
        },
        growth: Growth::Cactus,
        grip: 7.0,
        snow: 0.0,
        stars: 0.0,
    },
    Region {
        name: "Neon night",
        colours: Colours {
            sky_top: rgb(0x05060f),
            sky_low: rgb(0x34206b),
            sun: rgb(0xf4f6ff),
            sun_low: rgb(0xc9d2ff),
            far: rgb(0x1a1a55),
            near: rgb(0x10113a),
            ground: [rgb(0x0c2b3b), rgb(0x0a2533)],
            road: [rgb(0x20203a), rgb(0x1b1b32)],
            border: [rgb(0x00d1ff), rgb(0xff3df2)],
            line: rgb(0xb8f2ff),
        },
        growth: Growth::Tower,
        grip: 12.0,
        snow: 0.0,
        stars: 1.0,
    },
];

/// The number of the region at `position`. After the finish line it is still the last.
pub fn index_at(position: f64) -> usize {
    ((position / REGION) as usize).min(REGIONS.len() - 1)
}

/// Two regions, one fading into the other in the end of the first.
pub struct Fade {
    pub from: &'static Region,
    pub to: &'static Region,
    pub part: f64,
}

impl Fade {
    pub fn at(position: f64) -> Self {
        let position = position.clamp(0.0, LENGTH);
        let index = index_at(position);
        let gone = position / REGION - index as f64;
        Self {
            from: &REGIONS[index],
            to: &REGIONS[(index + 1).min(REGIONS.len() - 1)],
            part: ((gone - 0.85) / 0.15).clamp(0.0, 1.0),
        }
    }

    pub fn number(&self, of: impl Fn(&Region) -> f64) -> f64 {
        of(self.from) + (of(self.to) - of(self.from)) * self.part
    }

    pub fn colours(&self) -> Colours {
        let (a, b, t) = (&self.from.colours, &self.to.colours, self.part);
        let two = |a: [Vec4; 2], b: [Vec4; 2]| [mix(a[0], b[0], t), mix(a[1], b[1], t)];
        Colours {
            sky_top: mix(a.sky_top, b.sky_top, t),
            sky_low: mix(a.sky_low, b.sky_low, t),
            sun: mix(a.sun, b.sun, t),
            sun_low: mix(a.sun_low, b.sun_low, t),
            far: mix(a.far, b.far, t),
            near: mix(a.near, b.near, t),
            ground: two(a.ground, b.ground),
            road: two(a.road, b.road),
            border: two(a.border, b.border),
            line: mix(a.line, b.line, t),
        }
    }
}
