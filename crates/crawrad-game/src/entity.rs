//! Editing what is in a scene: its boxes and its texts.

use crawrad_note::note;

use crate::edit::find_scene_index;
use crate::flow::{Entity, Flow, Scene, Visual};
use crate::validate::is_snake_case;

/// Adds `piece` to `scene`; an empty name takes the first free `boxN` or `textN`.
///
/// # Errors
/// Returns an error if `scene` does not exist, or the piece is refused by [`set_entity`]'s rules.
#[note("game-entity-add")]
pub fn add_entity(flow: &mut Flow, scene: &str, mut piece: Entity) -> Result<String, String> {
    let idx = find_scene_index(flow, scene)?;
    let scene = &mut flow.scenes[idx];
    if piece.name.is_empty() {
        let stem = match piece.visual {
            Visual::Box { .. } => "box",
            Visual::Text { .. } => "text",
        };
        piece.name = free_name(scene, stem);
    }
    check_piece(scene, None, &piece)?;
    let name = piece.name.clone();
    scene.entities.push(piece);
    Ok(name)
}

/// Puts `piece` in the place of `name`; a new name is followed by `on_collide`.
///
/// # Errors
/// Returns an error if the scene or the piece does not exist, the name is taken or not
/// `snake_case`, the size is not above zero, the color is not `#rrggbb` or `#rrggbbaa`, or a piece that a
/// collision names would stop colliding.
#[note("game-entity-set")]
pub fn set_entity(flow: &mut Flow, scene: &str, name: &str, piece: Entity) -> Result<(), String> {
    let idx = find_scene_index(flow, scene)?;
    let scene = &mut flow.scenes[idx];
    let at = find_entity(scene, name)?;
    check_piece(scene, Some(at), &piece)?;
    if !piece.collides
        && let Some(hit) = scene.on_collide.iter().find(|c| c.a == name || c.b == name)
    {
        return Err(format!(
            "`{name}` is in the collision `{}` — remove that collision before `collides` is off",
            hit.handler
        ));
    }
    for hit in &mut scene.on_collide {
        for side in [&mut hit.a, &mut hit.b] {
            if side == name {
                side.clone_from(&piece.name);
            }
        }
    }
    scene.entities[at] = piece;
    Ok(())
}

/// Takes `name` out of `scene`, with the collisions that name it.
///
/// # Errors
/// Returns an error if the scene or the piece does not exist.
#[note("game-entity-remove")]
pub fn remove_entity(flow: &mut Flow, scene: &str, name: &str) -> Result<(), String> {
    let idx = find_scene_index(flow, scene)?;
    let scene = &mut flow.scenes[idx];
    let at = find_entity(scene, name)?;
    scene.entities.remove(at);
    scene.on_collide.retain(|c| c.a != name && c.b != name);
    Ok(())
}

/// Moves `name` to `place` in the drawing order: 0 is behind everything.
///
/// # Errors
/// Returns an error if the scene or the piece does not exist.
#[note("game-entity-order")]
pub fn order_entity(flow: &mut Flow, scene: &str, name: &str, place: usize) -> Result<(), String> {
    let idx = find_scene_index(flow, scene)?;
    let scene = &mut flow.scenes[idx];
    let at = find_entity(scene, name)?;
    let piece = scene.entities.remove(at);
    let place = place.min(scene.entities.len());
    scene.entities.insert(place, piece);
    Ok(())
}

fn free_name(scene: &Scene, stem: &str) -> String {
    let mut n = 1usize;
    loop {
        let name = format!("{stem}{n}");
        if !scene.entities.iter().any(|e| e.name == name) {
            return name;
        }
        n += 1;
    }
}

fn find_entity(scene: &Scene, name: &str) -> Result<usize, String> {
    let at = scene.entities.iter().position(|e| e.name == name);
    at.ok_or_else(|| {
        let all: Vec<&str> = scene.entities.iter().map(|e| e.name.as_str()).collect();
        let listed = if all.is_empty() {
            "(none)".to_string()
        } else {
            all.join(", ")
        };
        format!(
            "no piece named `{name}` in `{}` — the pieces are {listed}",
            scene.name
        )
    })
}

/// `at` is the place of the piece that is being changed: its own name is free to it.
fn check_piece(scene: &Scene, at: Option<usize>, piece: &Entity) -> Result<(), String> {
    let name = &piece.name;
    if !is_snake_case(name) {
        return Err(format!(
            "the name `{name}` must be snake_case (small letters, digits and `_`, not a Rust keyword)"
        ));
    }
    let taken = |(i, e): (usize, &Entity)| Some(i) != at && e.name == *name;
    if scene.entities.iter().enumerate().any(taken) {
        return Err(format!(
            "`{}` already has a piece named `{name}` — pick a different name",
            scene.name
        ));
    }
    let r = &piece.rect;
    if ![r.x, r.y, r.w, r.h].iter().all(|v| v.is_finite()) || r.w <= 0.0 || r.h <= 0.0 {
        return Err(format!(
            "the size of `{name}` must be above zero — it is {} x {}",
            r.w, r.h
        ));
    }
    let color = match &piece.visual {
        Visual::Box { color } => color,
        Visual::Text { size, color, .. } => {
            if !size.is_finite() || *size <= 0.0 {
                return Err(format!(
                    "the letters of `{name}` must be above zero — the size is {size}"
                ));
            }
            color
        }
    };
    let digits = color.strip_prefix('#').unwrap_or_default();
    if !matches!(digits.len(), 6 | 8) || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!(
            "the color of `{name}` must be written `#rrggbb` or `#rrggbbaa` — it is `{color}`"
        ));
    }
    Ok(())
}
