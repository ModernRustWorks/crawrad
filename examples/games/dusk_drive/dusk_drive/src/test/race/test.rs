use super::*;
use crate::game::flow::{self, Scene, World};
use crate::game::state::State;
use crawrad_runtime_makepad::game::{Ctx, Key, Sound, Tone};

const FULL: Wheel = Wheel {
    faster: true,
    brake: false,
    turn: 0.0,
};

/// Someone who drives well: goes to where the next car is farthest, and keeps there.
fn steady(race: &Race) -> Wheel {
    let ahead = race.position + CAR_AHEAD;
    let room = |lane: f64| {
        let cars = race.cars.iter();
        let next = cars.filter(|car| car.z > ahead - 120.0 && (car.lane - lane).abs() < 0.5);
        next.map(|car| car.z - ahead).fold(5_500.0, f64::min) - (lane - race.x).abs() * 1_500.0
    };
    let lanes = [-0.75, -0.5, -0.25, 0.0, 0.25, 0.5, 0.75];
    let best = lanes
        .into_iter()
        .max_by(|a, b| room(*a).total_cmp(&room(*b)));
    let part = race.speed / TOP_SPEED;
    let outward = road::bend(race.position) * part * part * OUTWARD;
    let wanted = best.expect("a lane") - race.x;
    let turn = (wanted * 4.0 + outward - race.drift * 0.6).clamp(-1.0, 1.0);
    // A key is pressed or it is not
    let turn = if turn.abs() < 0.15 {
        0.0
    } else {
        turn.signum()
    };
    Wheel { turn, ..FULL }
}

#[test]
fn a_race_well_driven_arrives_and_gets_points_for_the_clock() {
    for seed in [1, 7, 99] {
        let mut race = Race::with_seed(seed);
        let mut all = Vec::new();
        for _ in 0..60 * 130 {
            let wheel = steady(&race);
            all.extend(race.step(wheel, 1.0 / 60.0));
        }
        assert_eq!(
            race.outcome,
            Outcome::Arrived,
            "stopped at {:.2} km",
            race.km()
        );
        all.retain(|happening| matches!(happening, Happening::Checkpoint(_)));
        assert_eq!(all, [1, 2, 3].map(Happening::Checkpoint));
        assert!(race.passed > 40, "passed {}", race.passed);
        let clock = (race.time_left * 200.0) as u64;
        assert_eq!(race.points(), 8_000 + race.passed * 50 + clock);
    }
}

#[test]
fn a_race_left_alone_runs_out_of_time() {
    let mut race = Race::default();
    let mut all = Vec::new();
    for _ in 0..60 * 70 {
        all.extend(race.step(Wheel::default(), 1.0 / 60.0));
    }
    assert_eq!(all, [Happening::OutOfTime]);
    assert_eq!(race.outcome, Outcome::OutOfTime);
    // And nothing moves any more
    let before = race.position;
    race.step(FULL, 1.0);
    assert!((race.position - before).abs() < f64::EPSILON);
}

#[test]
fn a_bump_takes_the_speed_and_the_car_goes_ahead() {
    let mut race = Race {
        speed: 9_000.0,
        ..Race::default()
    };
    race.cars.push(Car {
        z: CAR_AHEAD + 60.0,
        ..Car::default()
    });
    assert!(race.step(FULL, 0.01).contains(&Happening::Bump));
    assert!(race.speed < 5_000.0);
    assert!(
        race.step(FULL, 0.2).is_empty(),
        "one bump and not one a frame"
    );
}

#[test]
fn off_the_road_the_car_is_slow() {
    let mut race = Race {
        speed: TOP_SPEED,
        x: 1.5,
        ..Race::default()
    };
    for _ in 0..60 {
        race.x = 1.5;
        race.step(FULL, 1.0 / 60.0);
    }
    assert!(race.speed < TOP_SPEED * 0.4, "{}", race.speed);
}

#[test]
fn ice_obeys_the_wheel_later_than_asphalt() {
    let turned = |position: f64| {
        let mut race = Race {
            position,
            speed: 8_000.0,
            ..Race::default()
        };
        let wheel = Wheel { turn: 1.0, ..FULL };
        race.step(wheel, 0.2);
        race.drift
    };
    assert!(turned(REGION * 1.4) < turned(REGION * 0.4) * 0.5);
}

#[test]
fn a_slow_frame_and_many_quick_ones_are_the_same_race() {
    let mut slow = Race::default();
    let mut quick = Race::default();
    for _ in 0..40 {
        slow.step(FULL, 0.1);
        for _ in 0..12 {
            quick.step(FULL, 1.0 / 120.0);
        }
    }
    assert!((slow.position - quick.position).abs() < 200.0);
}

/// What happened in the race, and what was heard in the frame it happened.
type Told = Vec<(Happening, Vec<Tone>)>;

/// The game played through its scenes with the keys: the scene it is in at the end, the
/// race, and what was heard after it.
fn play(seconds: usize, keys: impl Fn(&Race) -> Vec<Key>) -> (Scene, Told, Vec<Tone>) {
    let (mut world, mut state) = (World::default(), State::default());
    // Nothing beats this: the best result of whoever runs the tests is left alone
    state.best = u64::MAX;
    world.scene = Scene::Driving;
    let (mut told, mut after) = (Vec::new(), Vec::new());
    for _ in 0..60 * seconds {
        let ctx = keys(&state.race)
            .into_iter()
            .fold(Ctx::test(), Ctx::with_key);
        let before = (world.scene, state.race.clone());
        world.sound = Sound::default();
        flow::step(&mut world, &mut state, &ctx);
        let heard = world.sound.effects().to_vec();
        if before.0 != Scene::Driving {
            after.extend(heard);
            continue;
        }
        let (mut same, side) = (before.1, |key| f64::from(ctx.down(key)));
        let turn = side(Key::Right) - side(Key::Left);
        for happening in same.step(Wheel { turn, ..FULL }, ctx.dt) {
            told.push((happening, heard.clone()));
        }
    }
    (world.scene, told, after)
}

#[test]
fn a_whole_race_is_won_and_everything_in_it_is_heard() {
    let (scene, told, melody) = play(130, |race| {
        let turn = steady(race).turn;
        let side = if turn > 0.0 { Key::Right } else { Key::Left };
        [Key::Up]
            .into_iter()
            .chain((turn != 0.0).then_some(side))
            .collect()
    });
    assert_eq!(scene, Scene::Finish);
    assert_eq!(told.last().expect("the end").0, Happening::Arrived);
    let silent = |what: &Happening| !matches!(what, Happening::Arrived);
    for (what, heard) in told.iter().filter(|(what, _)| silent(what)) {
        assert!(!heard.is_empty(), "{what:?} is not heard");
    }
    let checkpoints = |(what, _): &&(Happening, _)| matches!(what, Happening::Checkpoint(_));
    assert_eq!(told.iter().filter(checkpoints).count(), 3);
    assert_eq!(melody.len(), 14, "seven notes, of two voices");
}

#[test]
fn a_race_without_turning_bumps_is_heard_and_is_lost() {
    let (scene, told, melody) = play(140, |_| vec![Key::Up]);
    assert_eq!(scene, Scene::OutOfTime);
    let bumps: Vec<_> = (told.iter())
        .filter(|(what, _)| *what == Happening::Bump)
        .collect();
    assert!(!bumps.is_empty());
    assert!(bumps.iter().all(|(_, heard)| heard.len() >= 2));
    assert_eq!(melody.len(), 0, "the end was heard as the scene began");
}
