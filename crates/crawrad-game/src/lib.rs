//! Pure `.crawflow` game flow validator and Makepad code generator.

#![forbid(unsafe_code)]

pub mod edit;
pub mod emit;
pub mod flow;
pub mod picture;
pub mod validate;

pub use edit::{
    add_scene, add_transition, move_scene, next_free_trigger, parse_trigger, remove_scene,
    remove_transition, rename_scene, set_start, set_trigger, wire_event,
};
pub use emit::{dependencies, emit};
pub use flow::{
    CollideHandler, Entity, FIELD_HEIGHT, FIELD_WIDTH, Flow, Key, KeyHandler, Rect, Scene,
    Transition, Trigger, Visual,
};
pub use picture::{picture, scene_events, scene_file};
pub use validate::{Problem, validate};

#[cfg(test)]
#[path = "test/edit/test.rs"]
mod edit_test;

#[cfg(test)]
#[path = "test/validate/test.rs"]
mod validate_test;

#[cfg(test)]
#[path = "test/emit/test.rs"]
mod emit_test;

#[cfg(test)]
#[path = "test/picture/test.rs"]
mod picture_test;
