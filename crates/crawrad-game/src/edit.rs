//! Pure structural editing operations on a [`Flow`].

use crawrad_note::note;

use crate::emit::to_snake_case;
use crate::flow::{Flow, Key, Scene, Transition, Trigger};
use crate::validate::{is_snake_case, is_upper_camel};

const TRIGGER_PARSE_ERR: &str = "write `Key Space`, `After 3 s` or `If handler_name` — keys are Space, Enter, Escape, Up, Down, Left, Right, W, S, A, D";

/// Appends an empty scene; with no name it picks the first free `SceneN`.
///
/// # Errors
/// Returns an error if `name` is not valid `UpperCamelCase` or already exists in `flow`.
#[note("game-edit-add-scene")]
pub fn add_scene(flow: &mut Flow, name: Option<&str>) -> Result<String, String> {
    let chosen = match name {
        Some(raw) => {
            validate_new_scene_name(flow, raw)?;
            raw.to_string()
        }
        None => {
            let free = |n: &usize| !flow.scenes.iter().any(|s| s.name == format!("Scene{n}"));
            let n = (2..=flow.scenes.len() + 2).find(free).unwrap_or(2);
            format!("Scene{n}")
        }
    };
    flow.scenes.push(Scene {
        name: chosen.clone(),
        entities: Vec::new(),
        on_enter: None,
        on_update: None,
        on_exit: None,
        on_key: Vec::new(),
        on_collide: Vec::new(),
        at: None,
    });
    Ok(chosen)
}

/// Renames scene `old` to `new`, updating `start` and all transitions.
///
/// # Errors
/// Returns an error if `old` does not exist, `new` is not `UpperCamelCase`, or `new` is already taken.
#[note("game-edit-rename-scene")]
pub fn rename_scene(flow: &mut Flow, old: &str, new: &str) -> Result<(), String> {
    check_upper_camel(new)?;
    let idx = find_scene_index(flow, old)?;
    if old == new {
        return Ok(());
    }
    if flow.scenes.iter().any(|s| s.name == new) {
        return Err(format!(
            "a scene named `{new}` already exists — pick a different name"
        ));
    }
    flow.scenes[idx].name = new.to_string();
    if flow.start == old {
        flow.start = new.to_string();
    }
    for tr in &mut flow.transitions {
        if tr.from == old {
            tr.from = new.to_string();
        }
        if tr.to == old {
            tr.to = new.to_string();
        }
    }
    Ok(())
}

/// Removes scene `name` and every transition touching it.
///
/// # Errors
/// Returns an error if `name` does not exist or is currently the `start` scene.
#[note("game-edit-remove-scene")]
pub fn remove_scene(flow: &mut Flow, name: &str) -> Result<(), String> {
    let idx = find_scene_index(flow, name)?;
    if flow.start == name {
        return Err(format!(
            "cannot remove the start scene `{name}` — make another scene the start first"
        ));
    }
    flow.scenes.remove(idx);
    flow.transitions.retain(|t| t.from != name && t.to != name);
    Ok(())
}

/// Sets `flow.start` to `name`.
///
/// # Errors
/// Returns an error if no scene named `name` exists in `flow`.
#[note("game-edit-set-start")]
pub fn set_start(flow: &mut Flow, name: &str) -> Result<(), String> {
    find_scene_index(flow, name)?;
    flow.start = name.to_string();
    Ok(())
}

/// Appends a transition between `from` and `to` and returns its new index.
///
/// # Errors
/// Returns an error if either scene is missing, the timer is non-positive, or the exact transition already exists.
#[note("game-edit-add-transition")]
pub fn add_transition(
    flow: &mut Flow,
    from: &str,
    to: &str,
    trigger: Trigger,
) -> Result<usize, String> {
    find_scene_index(flow, from)?;
    find_scene_index(flow, to)?;
    validate_trigger(&trigger)?;
    if flow
        .transitions
        .iter()
        .any(|t| t.from == from && t.to == to && t.trigger == trigger)
    {
        return Err(format!(
            "a transition from `{from}` to `{to}` with that trigger already exists"
        ));
    }
    flow.transitions.push(Transition {
        from: from.to_string(),
        to: to.to_string(),
        trigger,
    });
    Ok(flow.transitions.len() - 1)
}

/// Replaces the trigger of the transition at `index`.
///
/// # Errors
/// Returns an error if `index` is out of range, the timer is non-positive, or another transition shares the same route and trigger.
#[note("game-edit-set-trigger")]
pub fn set_trigger(flow: &mut Flow, index: usize, trigger: Trigger) -> Result<(), String> {
    check_transition_index(flow, index, "edit")?;
    validate_trigger(&trigger)?;
    let from = &flow.transitions[index].from;
    let to = &flow.transitions[index].to;
    if flow
        .transitions
        .iter()
        .enumerate()
        .any(|(i, t)| i != index && t.from == *from && t.to == *to && t.trigger == trigger)
    {
        return Err(format!(
            "a transition from `{from}` to `{to}` with that trigger already exists"
        ));
    }
    flow.transitions[index].trigger = trigger;
    Ok(())
}

/// Parses a trigger string such as `Key Space`, `After 3 s`, or `If handler_name`.
///
/// # Errors
/// Returns an error listing the three valid trigger forms when `text` cannot be parsed.
#[note("game-edit-parse-trigger")]
pub fn parse_trigger(text: &str) -> Result<Trigger, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(TRIGGER_PARSE_ERR.to_string());
    }
    let parsed = match trimmed.split_once(char::is_whitespace) {
        Some((head, tail)) => {
            let tail = tail.trim();
            if head.eq_ignore_ascii_case("key") {
                parse_key(tail).map(Trigger::Key)
            } else if head.eq_ignore_ascii_case("after") || head.eq_ignore_ascii_case("timer") {
                parse_timer(tail)
            } else if head.eq_ignore_ascii_case("if") || head.eq_ignore_ascii_case("condition") {
                is_snake_case(tail).then(|| Trigger::Condition(tail.to_string()))
            } else {
                parse_timer(trimmed)
            }
        }
        None => parse_key(trimmed)
            .map(Trigger::Key)
            .or_else(|| parse_timer(trimmed)),
    };
    parsed.ok_or_else(|| TRIGGER_PARSE_ERR.to_string())
}

/// Picks the first unused trigger between `from` and `to`.
#[note("game-edit-next-free-trigger")]
pub fn next_free_trigger(flow: &Flow, from: &str, to: &str) -> Trigger {
    let used = |tr: &Trigger| {
        flow.transitions
            .iter()
            .any(|t| t.from == from && t.to == to && t.trigger == *tr)
    };
    for candidate in [Trigger::Key(Key::Space), Trigger::Key(Key::Enter)] {
        if !used(&candidate) {
            return candidate;
        }
    }
    let mut secs = 2u64;
    loop {
        let candidate = Trigger::Timer(secs as f64);
        if !used(&candidate) {
            return candidate;
        }
        secs += 1;
    }
}

/// Names the handler of a scene's `OnEnter`, `OnUpdate` or `OnExit` and returns it.
///
/// # Errors
/// Returns an error if `scene` does not exist or `event` is not `OnEnter`, `OnUpdate`, or `OnExit`.
#[note("game-edit-wire-event")]
pub fn wire_event(flow: &mut Flow, scene: &str, event: &str) -> Result<String, String> {
    let idx = find_scene_index(flow, scene)?;
    let (slot, suffix) = match event {
        "OnEnter" => (&mut flow.scenes[idx].on_enter, "on_enter"),
        "OnUpdate" => (&mut flow.scenes[idx].on_update, "on_update"),
        "OnExit" => (&mut flow.scenes[idx].on_exit, "on_exit"),
        _ => {
            return Err(
                "`OnKey`/`OnCollide` rows are wired through MCP for now — the canvas wires OnEnter, OnUpdate and OnExit"
                    .to_string(),
            );
        }
    };
    if let Some(existing) = slot {
        return Ok(existing.clone());
    }
    let name = format!("{}_{suffix}", to_snake_case(scene));
    *slot = Some(name.clone());
    Ok(name)
}

/// Removes the transition at `index`.
///
/// # Errors
/// Returns an error if `index` is out of range for `flow.transitions`.
#[note("game-edit-remove-transition")]
pub fn remove_transition(flow: &mut Flow, index: usize) -> Result<(), String> {
    check_transition_index(flow, index, "remove")?;
    flow.transitions.remove(index);
    Ok(())
}

/// Sets scene `name`'s canvas position to `(x.max(0.0), y.max(0.0))`.
///
/// # Errors
/// Returns an error if no scene named `name` exists in `flow`.
#[note("game-edit-move-scene")]
pub fn move_scene(flow: &mut Flow, name: &str, x: f64, y: f64) -> Result<(), String> {
    let idx = find_scene_index(flow, name)?;
    flow.scenes[idx].at = Some((x.max(0.0), y.max(0.0)));
    Ok(())
}

fn check_transition_index(flow: &Flow, index: usize, verb: &str) -> Result<(), String> {
    if index >= flow.transitions.len() {
        return Err(if flow.transitions.is_empty() {
            format!("there are no transitions to {verb}")
        } else {
            format!(
                "no transition at index {index} — valid indices are 0..{}",
                flow.transitions.len()
            )
        });
    }
    Ok(())
}

fn validate_trigger(trigger: &Trigger) -> Result<(), String> {
    if let Trigger::Timer(secs) = *trigger
        && (!secs.is_finite() || secs <= 0.0)
    {
        return Err(format!(
            "timer duration {secs}s must be greater than 0 — pass a positive number of seconds"
        ));
    }
    Ok(())
}

fn parse_key(s: &str) -> Option<Key> {
    match s.to_ascii_lowercase().as_str() {
        "space" => Some(Key::Space),
        "enter" => Some(Key::Enter),
        "escape" => Some(Key::Escape),
        "up" => Some(Key::Up),
        "down" => Some(Key::Down),
        "left" => Some(Key::Left),
        "right" => Some(Key::Right),
        "w" => Some(Key::W),
        "s" => Some(Key::S),
        "a" => Some(Key::A),
        "d" => Some(Key::D),
        _ => None,
    }
}

fn parse_timer(raw: &str) -> Option<Trigger> {
    let trimmed = raw.trim();
    let num = trimmed.strip_suffix(['s', 'S']).unwrap_or(trimmed).trim();
    let secs: f64 = num.parse().ok()?;
    (secs.is_finite() && secs > 0.0).then_some(Trigger::Timer(secs))
}

fn check_upper_camel(name: &str) -> Result<(), String> {
    if !is_upper_camel(name) {
        return Err(format!(
            "scene name `{name}` must be UpperCamelCase (letters and digits starting with an uppercase letter, not a Rust keyword)"
        ));
    }
    Ok(())
}

fn validate_new_scene_name(flow: &Flow, name: &str) -> Result<(), String> {
    check_upper_camel(name)?;
    if flow.scenes.iter().any(|s| s.name == name) {
        return Err(format!(
            "a scene named `{name}` already exists — pick a different name"
        ));
    }
    Ok(())
}

fn find_scene_index(flow: &Flow, name: &str) -> Result<usize, String> {
    flow.scenes
        .iter()
        .position(|s| s.name == name)
        .ok_or_else(|| {
            let listed = if flow.scenes.is_empty() {
                "(none)".to_string()
            } else {
                flow.scenes
                    .iter()
                    .map(|s| s.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            format!("no scene named `{name}` — the scenes are {listed}")
        })
}
