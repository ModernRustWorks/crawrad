//! The keys and the collisions of a scene: from what a person writes to a handler.

use crawrad_note::note;

use crate::edit::{find_scene_index, parse_key};
use crate::emit::to_snake_case;
use crate::flow::{CollideHandler, Flow, Key, KeyHandler, Scene};

/// What to write to have an event, said when something else was written.
const FORMS: &str = "an event is `Key Left` or `player hits coin`";

/// Something that happens in a scene besides its start, each frame and its end.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Happens {
    Key(Key),
    Hit(String, String),
}

fn parse(text: &str) -> Result<Happens, String> {
    let said = text.trim();
    let after = |head: &str| said.strip_prefix(head).map(str::trim);
    let pair = after("OnCollide").unwrap_or(said);
    let hit = pair
        .split_once(" hits ")
        .or_else(|| pair.split_once('\u{00d7}'));
    if let Some((a, b)) = hit {
        return Ok(Happens::Hit(a.trim().to_string(), b.trim().to_string()));
    }
    let key = after("OnKey").or_else(|| after("Key ")).unwrap_or(said);
    parse_key(key)
        .map(Happens::Key)
        .ok_or_else(|| format!("`{said}` is not an event: {FORMS}"))
}

/// The piece `name` of `scene`, that from now on collides.
fn hit_piece(scene: &mut Scene, name: &str) -> Result<(), String> {
    let all: Vec<&str> = scene.entities.iter().map(|e| e.name.as_str()).collect();
    let missing = format!(
        "{} has no piece `{name}`: it has {}",
        scene.name,
        if all.is_empty() {
            "none".to_string()
        } else {
            all.join(", ")
        }
    );
    let piece = scene.entities.iter_mut().find(|e| e.name == name);
    piece.ok_or(missing)?.collides = true;
    Ok(())
}

/// Names the handler of a key or a collision written as `Key Left` or `player hits coin`.
pub(crate) fn wire(flow: &mut Flow, scene: usize, text: &str) -> Result<String, String> {
    let scene = &mut flow.scenes[scene];
    let start = to_snake_case(&scene.name);
    match parse(text)? {
        Happens::Key(key) => {
            if let Some(old) = scene.on_key.iter().find(|k| k.key == key) {
                return Ok(old.handler.clone());
            }
            let handler = format!("{start}_on_key_{}", to_snake_case(key.variant_name()));
            scene.on_key.push(KeyHandler {
                key,
                handler: handler.clone(),
            });
            Ok(handler)
        }
        Happens::Hit(a, b) => {
            if a == b {
                return Err(format!("`{a}` cannot hit itself"));
            }
            hit_piece(scene, &a)?;
            hit_piece(scene, &b)?;
            let same = |c: &&CollideHandler| (c.a == a && c.b == b) || (c.a == b && c.b == a);
            if let Some(old) = scene.on_collide.iter().find(same) {
                return Ok(old.handler.clone());
            }
            let handler = format!("{start}_on_{a}_hits_{b}");
            scene.on_collide.push(CollideHandler {
                a,
                b,
                handler: handler.clone(),
            });
            Ok(handler)
        }
    }
}

/// Takes the handler off an event of a scene; its function stays in the code.
///
/// # Errors
/// Returns an error if the scene does not exist or has no such event.
#[note("game-event-unwire")]
pub fn unwire_event(flow: &mut Flow, scene: &str, event: &str) -> Result<(), String> {
    let at = find_scene_index(flow, scene)?;
    let scene = &mut flow.scenes[at];
    let had = match event {
        "OnEnter" => scene.on_enter.take().is_some(),
        "OnUpdate" => scene.on_update.take().is_some(),
        "OnExit" => scene.on_exit.take().is_some(),
        _ => {
            let before = scene.on_key.len() + scene.on_collide.len();
            match parse(event)? {
                Happens::Key(key) => scene.on_key.retain(|k| k.key != key),
                Happens::Hit(a, b) => scene.on_collide.retain(|c| c.a != a || c.b != b),
            }
            before > scene.on_key.len() + scene.on_collide.len()
        }
    };
    let name = &scene.name;
    had.then_some(())
        .ok_or_else(|| format!("{name} has no handler for `{event}`"))
}

#[cfg(test)]
#[path = "test/event/test.rs"]
mod tests;
