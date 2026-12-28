//! What is drawn with shapes: a car, a disc and a few more.

use crawrad_runtime_makepad::game::{Sketch, Vec4};

use super::regions::{clear, mix, rgb};

/// The colours of a car.
pub struct CarLook {
    body: Vec4,
    roof: Vec4,
    glass: Vec4,
}

pub const PLAYER: CarLook = CarLook {
    body: rgb(0xf0304f),
    roof: rgb(0xb91c3c),
    glass: rgb(0x1c2340),
};

const TRAFFIC: [CarLook; 5] = [
    CarLook {
        body: rgb(0x2f9bff),
        roof: rgb(0x1f6fbd),
        glass: rgb(0x14203a),
    },
    CarLook {
        body: rgb(0xffc233),
        roof: rgb(0xc98f14),
        glass: rgb(0x2a2030),
    },
    CarLook {
        body: rgb(0xf4f5f7),
        roof: rgb(0xc2c8d2),
        glass: rgb(0x22293a),
    },
    CarLook {
        body: rgb(0x35c98a),
        roof: rgb(0x208a5d),
        glass: rgb(0x132a28),
    },
    CarLook {
        body: rgb(0x9a6bff),
        roof: rgb(0x6a43c4),
        glass: rgb(0x1d1638),
    },
];

pub fn look(number: usize) -> &'static CarLook {
    &TRAFFIC[number % TRAFFIC.len()]
}

/// The back of a car whose wheels touch `y`, with its middle at `x`.
///
/// `lean` is how much its roof goes to a side, and `braking` lights its lamps.
pub fn car(
    sketch: &mut Sketch,
    x: f64,
    y: f64,
    wide: f64,
    look: &CarLook,
    lean: f64,
    braking: bool,
) {
    let mut car = Painter {
        sketch,
        x,
        y,
        wide,
        lean,
    };
    let black = rgb(0x0a0b10);
    let dark = mix(look.body, black, 0.45);
    let light = mix(look.body, rgb(0xffffff), 0.35);

    car.part((-0.56, 0.03), (0.56, 0.03), -0.03, clear(black, 0.45));
    // Wheels
    car.part((-0.47, 0.20), (-0.29, 0.20), 0.0, black);
    car.part((0.29, 0.20), (0.47, 0.20), 0.0, black);
    // The cabin and its glass
    car.slab((-0.40, 0.40), 0.36, (-0.27, 0.27), 0.63, look.roof);
    car.slab((-0.34, 0.34), 0.39, (-0.235, 0.235), 0.585, look.glass);
    car.slab(
        (-0.30, -0.12),
        0.41,
        (-0.21, -0.12),
        0.565,
        clear(light, 0.22),
    );
    // The body, lit from above
    car.slab((-0.50, 0.50), 0.10, (-0.50, 0.50), 0.30, look.body);
    car.slab((-0.50, 0.50), 0.30, (-0.44, 0.44), 0.40, light);
    car.slab((-0.50, 0.50), 0.10, (-0.50, 0.50), 0.16, dark);
    // Between the lamps
    car.slab((-0.26, 0.26), 0.19, (-0.26, 0.26), 0.31, dark);
    car.slab((-0.12, 0.12), 0.205, (-0.12, 0.12), 0.27, rgb(0xf3f0d7));
    let lamp = if braking {
        rgb(0xff5a4d)
    } else {
        rgb(0xb3182b)
    };
    for side in [-1.0, 1.0] {
        if braking {
            car.around(side * 0.385, 0.25, 0.17, clear(lamp, 0.28));
        }
        let (a, b) = (side * 0.47, side * 0.30);
        car.slab((a.min(b), a.max(b)), 0.20, (a.min(b), a.max(b)), 0.30, lamp);
        let end = side * 0.22;
        car.slab(
            (end - 0.045, end + 0.045),
            0.07,
            (end - 0.045, end + 0.045),
            0.115,
            black,
        );
    }
    // A wing over the back
    car.slab((-0.46, 0.46), 0.44, (-0.46, 0.46), 0.475, dark);
}

struct Painter<'a> {
    sketch: &'a mut Sketch,
    x: f64,
    y: f64,
    wide: f64,
    lean: f64,
}

impl Painter<'_> {
    fn at(&self, side: f64, up: f64) -> (f64, f64) {
        let tilt = self.lean * side * 0.35;
        let x = self.x + (side + self.lean * up) * self.wide;
        (x, self.y - (up - tilt * up.min(0.4)) * self.wide)
    }

    /// A shape from one height to another, each with its own two sides.
    fn slab(&mut self, low: (f64, f64), from: f64, high: (f64, f64), to: f64, color: Vec4) {
        let corners = [
            self.at(high.0, to),
            self.at(high.1, to),
            self.at(low.1, from),
            self.at(low.0, from),
        ];
        self.sketch.quad(corners, color);
    }

    /// A shape that stands on the road, and does not lean.
    fn part(&mut self, left: (f64, f64), right: (f64, f64), floor: f64, color: Vec4) {
        let at = |side: f64, up: f64| (self.x + side * self.wide, self.y - up * self.wide);
        let corners = [
            at(left.0, left.1),
            at(right.0, right.1),
            at(right.0, floor),
            at(left.0, floor),
        ];
        self.sketch.quad(corners, color);
    }

    fn around(&mut self, side: f64, up: f64, radius: f64, color: Vec4) {
        let (x, y) = self.at(side, up);
        disc(self.sketch, x, y, radius * self.wide, color);
    }
}

/// A disc, of slices from its top to its bottom.
pub fn disc(sketch: &mut Sketch, x: f64, y: f64, radius: f64, color: Vec4) {
    disc_of(sketch, x, y, radius, |_| Some(color));
}

/// A disc whose colour, or lack of one, depends on how far down it is: from 0 to 1.
pub fn disc_of(
    sketch: &mut Sketch,
    x: f64,
    y: f64,
    radius: f64,
    color: impl Fn(f64) -> Option<Vec4>,
) {
    // Cut by angle, so the slices are thin where the edge is flat: of one height
    // each, the top of a large moon was seen as straight lines.
    // A glow keeps to fewer: where two of its slices meet, the joint shows.
    let most = if color(0.0).is_some_and(|c| c.w < 0.99) {
        36.0
    } else {
        96.0
    };
    let slices = radius.clamp(8.0, most) as usize;
    let cut =
        |slice: usize| (1.0 - (std::f64::consts::PI * slice as f64 / slices as f64).cos()) / 2.0;
    let edge = |part: f64| {
        let up = 1.0 - 2.0 * part;
        (radius * (1.0 - up * up).max(0.0).sqrt(), y - up * radius)
    };
    for slice in 0..slices {
        let (from, to) = (cut(slice), cut(slice + 1));
        if let Some(color) = color((from + to) / 2.0) {
            let ((top, y0), (low, y1)) = (edge(from), edge(to));
            // A little under the next one: what is seen through would show it twice
            let under = if color.w > 0.99 && to < 1.0 { 1.0 } else { 0.0 };
            let corners = [
                (x - top, y0),
                (x + top, y0),
                (x + low, y1 + under),
                (x - low, y1 + under),
            ];
            sketch.quad(corners, color);
        }
    }
}
