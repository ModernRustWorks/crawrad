//! The rules of the race. Nothing here draws, sounds or reads a key.

use super::regions::{Fade, REGIONS, index_at};
use super::road;

/// Units of road in a kilometre.
pub const KM: f64 = 144_000.0;
/// How long a region is.
pub const REGION: f64 = 2.0 * KM;
/// Where the finish line is.
pub const LENGTH: f64 = REGION * REGIONS.len() as f64;

pub const TOP_SPEED: f64 = 12_000.0;
/// How far ahead of the eye the car of the player is: where it touches the others.
pub const CAR_AHEAD: f64 = 240.0;

const START_TIME: f64 = 62.0;
/// What a checkpoint adds to the clock.
pub const CHECKPOINT_TIME: f64 = 25.0;
const PUSH: f64 = 4_800.0;
const BRAKE: f64 = 9_000.0;
const ROLL: f64 = 2_400.0;
const STEER: f64 = 1.9;
const OUTWARD: f64 = 0.7;
/// Off the road the car goes no faster than this part of its top speed.
const ROUGH: f64 = 0.35;
/// Seconds between a car and the next in each region: more of them each time.
const TRAFFIC_EVERY: [f64; 4] = [2.0, 1.7, 1.5, 1.3];
const TRAFFIC_FROM: f64 = 30_000.0;
/// No step of the rules is longer: a slow frame does not take a car through another.
const STEP: f64 = 1.0 / 120.0;

/// What the player asks for.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wheel {
    pub faster: bool,
    pub brake: bool,
    /// From -1, all to the left, to 1.
    pub turn: f64,
}

/// A car of the traffic.
#[derive(Clone, Copy, Debug, Default)]
pub struct Car {
    pub z: f64,
    /// Where across the road: -1 is its left border and 1 the right one.
    pub lane: f64,
    pub speed: f64,
    pub look: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Outcome {
    #[default]
    Racing,
    Arrived,
    OutOfTime,
}

/// What happened in a moment, to be heard and told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Happening {
    Bump,
    Passed,
    /// The region that begins.
    Checkpoint(usize),
    Arrived,
    OutOfTime,
}

#[derive(Clone, Debug)]
pub struct Race {
    pub position: f64,
    pub speed: f64,
    pub x: f64,
    pub wheel: Wheel,
    /// How fast it goes sideways.
    pub drift: f64,
    pub time_left: f64,
    pub cars: Vec<Car>,
    pub passed: u64,
    pub outcome: Outcome,
    /// How much is left of the shake of the last bump, from 1 to 0.
    pub shake: f64,
    /// What is told to the player, and for how long still.
    pub notice: (String, f64),
    next_car: f64,
    side: f64,
    seed: u64,
}

impl Default for Race {
    fn default() -> Self {
        Self {
            position: 0.0,
            speed: 0.0,
            x: 0.0,
            wheel: Wheel::default(),
            drift: 0.0,
            time_left: START_TIME,
            cars: Vec::new(),
            passed: 0,
            outcome: Outcome::Racing,
            shake: 0.0,
            notice: (REGIONS[0].name.to_string(), 2.5),
            next_car: 0.0,
            side: 1.0,
            seed: 0x5eed_1234,
        }
    }
}

impl Race {
    /// A race with cars of its own: the same `seed` always has the same ones.
    pub fn with_seed(seed: u64) -> Self {
        Self {
            seed,
            ..Self::default()
        }
    }

    /// A race already at top speed, for the road that goes by behind the title.
    pub fn on_show() -> Self {
        Self {
            speed: TOP_SPEED * 0.55,
            ..Self::default()
        }
    }

    /// Kilometres driven.
    pub fn km(&self) -> f64 {
        self.position.min(LENGTH) / KM
    }

    /// The metres, fifty for each car left behind, and what was left on the clock.
    pub fn points(&self) -> u64 {
        let clock = match self.outcome {
            Outcome::Arrived => (self.time_left * 200.0) as u64,
            _ => 0,
        };
        (self.km() * 1000.0) as u64 + self.passed * 50 + clock
    }

    pub fn off_road(&self) -> bool {
        self.x.abs() > 1.0
    }

    /// Lets `seconds` go by with the wheel as it is.
    pub fn step(&mut self, wheel: Wheel, seconds: f64) -> Vec<Happening> {
        let mut all = Vec::new();
        let mut left = seconds.clamp(0.0, 0.25);
        while left > 0.0 && self.outcome == Outcome::Racing {
            let dt = left.min(STEP);
            left -= dt;
            self.drive(wheel, dt);
            self.move_traffic(dt, &mut all);
            self.touch(&mut all);
            self.look_at_the_clock(dt, &mut all);
        }
        all
    }

    /// The road goes by, with nobody at the wheel and no clock.
    pub fn stroll(&mut self, seconds: f64) {
        self.position = (self.position + self.speed * seconds) % LENGTH;
        self.move_traffic(seconds, &mut Vec::new());
        let ahead = self.position + CAR_AHEAD;
        // It keeps to the side that is free
        let near = |car: &&Car| (0.0..5_000.0).contains(&(car.z - ahead));
        let wanted = match self.cars.iter().find(near) {
            Some(car) if car.lane > 0.0 => -0.45,
            Some(_) => 0.45,
            None => self.x,
        };
        self.wheel.turn = ((wanted - self.x) * 4.0).clamp(-1.0, 1.0);
        self.x += (wanted - self.x) * (2.5 * seconds).min(1.0);
    }

    fn drive(&mut self, wheel: Wheel, dt: f64) {
        self.wheel = wheel;
        let push = match (wheel.brake, wheel.faster) {
            (true, _) => -BRAKE,
            (_, true) => PUSH * (1.15 - self.speed / TOP_SPEED),
            _ => -ROLL,
        };
        self.speed += push * dt;
        if self.off_road() && self.speed > TOP_SPEED * ROUGH {
            self.speed -= BRAKE * 1.4 * dt;
        }
        self.speed = self.speed.clamp(0.0, TOP_SPEED);

        // The wheel asks for a speed sideways, and the grip says how soon the car obeys
        let part = self.speed / TOP_SPEED;
        let wanted = wheel.turn * STEER * part.clamp(0.0, 1.0).sqrt();
        let grip = Fade::at(self.position).number(|region| region.grip);
        self.drift += (wanted - self.drift) * (grip * dt).min(1.0);
        // A bend pushes the car to its outside
        let outward = road::bend(self.position) * part * part * OUTWARD;
        self.x = (self.x + (self.drift - outward) * dt).clamp(-1.7, 1.7);
        self.position += self.speed * dt;
        self.shake = (self.shake - dt * 2.5).max(0.0);
    }

    fn move_traffic(&mut self, dt: f64, all: &mut Vec<Happening>) {
        for car in &mut self.cars {
            car.z += car.speed * dt;
        }
        let (behind, too_far) = (self.position, self.position + TRAFFIC_FROM * 1.5);
        let before = self.cars.len();
        self.cars.retain(|car| car.z > behind);
        for _ in self.cars.len()..before {
            self.passed += 1;
            all.push(Happening::Passed);
        }
        self.cars.retain(|car| car.z < too_far);

        self.next_car -= dt;
        if self.next_car <= 0.0 {
            self.next_car += TRAFFIC_EVERY[index_at(self.position)];
            // One side and then the other: there is always a way through
            self.side = -self.side;
            let car = Car {
                z: self.position + TRAFFIC_FROM,
                lane: self.side * (0.22 + self.chance() * 0.5),
                speed: TOP_SPEED * (0.38 + self.chance() * 0.14),
                look: (self.chance() * 100.0) as usize,
            };
            if car.z < LENGTH {
                self.cars.push(car);
            }
        }
    }

    fn touch(&mut self, all: &mut Vec<Happening>) {
        let (at, x) = (self.position + CAR_AHEAD, self.x);
        let touched = |car: &&mut Car| (car.z - at).abs() < 90.0 && (car.lane - x).abs() < 0.42;
        if let Some(car) = self.cars.iter_mut().find(touched) {
            car.z = at + 500.0;
            car.speed = car.speed.max(self.speed * 0.6);
            self.speed *= 0.5;
            self.shake = 1.0;
            all.push(Happening::Bump);
        }
    }

    fn look_at_the_clock(&mut self, dt: f64, all: &mut Vec<Happening>) {
        self.time_left = (self.time_left - dt).max(0.0);
        self.notice.1 = (self.notice.1 - dt).max(0.0);
        let before = index_at(self.position - self.speed * dt);
        let now = index_at(self.position);
        if now > before {
            self.time_left += CHECKPOINT_TIME;
            all.push(Happening::Checkpoint(now));
        }
        if self.position >= LENGTH {
            self.outcome = Outcome::Arrived;
            all.push(Happening::Arrived);
        } else if self.time_left <= 0.0 {
            self.outcome = Outcome::OutOfTime;
            all.push(Happening::OutOfTime);
        }
    }

    /// The next number by chance, from 0 to 1. The same race always has the same ones.
    fn chance(&mut self) -> f64 {
        self.seed = self
            .seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.seed >> 32) as f64 / f64::from(u32::MAX)
    }
}

#[cfg(test)]
#[path = "../../test/race/test.rs"]
mod tests;
