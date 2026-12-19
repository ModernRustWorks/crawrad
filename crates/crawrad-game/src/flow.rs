//! Data types for a `.crawflow` game flow description.

use crawrad_note::note;
use serde::{Deserialize, Serialize};

/// Logical playfield width in pixels.
#[note("game-field-width")]
pub const FIELD_WIDTH: f64 = 800.0;

/// Logical playfield height in pixels.
#[note("game-field-height")]
pub const FIELD_HEIGHT: f64 = 600.0;

/// Top-level `.crawflow` game definition.
#[note("game-flow")]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Flow {
    /// Format version (currently `1`).
    pub version: u32,
    /// Name of the initial scene.
    pub start: String,
    /// Scenes in the game.
    pub scenes: Vec<Scene>,
    /// Scene transitions evaluated in order.
    #[serde(default)]
    pub transitions: Vec<Transition>,
}

impl Flow {
    /// Deserializes a [`Flow`] from a JSON string.
    #[note("game-flow-from-json")]
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    /// Serializes this [`Flow`] to pretty-printed JSON.
    #[note("game-flow-to-json")]
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

/// A single game scene with entities and lifecycle handlers.
#[note("game-scene")]
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Scene {
    /// Scene name (`UpperCamelCase`).
    pub name: String,
    /// Entities belonging to this scene.
    #[serde(default)]
    pub entities: Vec<Entity>,
    /// Optional handler called when entering this scene.
    #[serde(default)]
    pub on_enter: Option<String>,
    /// Optional handler called once per frame while in this scene.
    #[serde(default)]
    pub on_update: Option<String>,
    /// Optional handler called when leaving this scene.
    #[serde(default)]
    pub on_exit: Option<String>,
    /// Handlers invoked on key press while in this scene.
    #[serde(default)]
    pub on_key: Vec<KeyHandler>,
    /// Handlers invoked when two colliding entities overlap.
    #[serde(default)]
    pub on_collide: Vec<CollideHandler>,
    /// Optional top-left canvas position set by dragging.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<(f64, f64)>,
}

/// An entity in a scene, positioned in an 800x600 logical playfield.
#[note("game-entity")]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entity {
    /// Entity name (`snake_case`).
    pub name: String,
    /// Bounding rectangle in logical pixels (`800x600`).
    pub rect: Rect,
    /// Visual appearance.
    pub visual: Visual,
    /// Whether this entity participates in collision checks.
    #[serde(default)]
    pub collides: bool,
}

/// Axis-aligned rectangle in logical playfield pixels.
#[note("game-rect")]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    /// Left edge X coordinate.
    pub x: f64,
    /// Top edge Y coordinate.
    pub y: f64,
    /// Width in logical pixels.
    pub w: f64,
    /// Height in logical pixels.
    pub h: f64,
}

/// How an entity is drawn on the playfield.
#[note("game-visual")]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Visual {
    /// A solid colored rectangle (`"#rrggbb"`).
    Box { color: String },
    /// A text label (`"#rrggbb"`).
    Text {
        text: String,
        size: f64,
        color: String,
    },
}

/// Binds a key press in a scene to a handler function.
#[note("game-key-handler")]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyHandler {
    /// Key that triggers the handler on press.
    pub key: Key,
    /// Handler function name (`snake_case`).
    pub handler: String,
}

/// Binds an overlap between two entities in a scene to a handler function.
#[note("game-collide-handler")]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollideHandler {
    /// First entity name in the scene.
    pub a: String,
    /// Second entity name in the scene.
    pub b: String,
    /// Handler function name (`snake_case`).
    pub handler: String,
}

/// A transition between two scenes.
#[note("game-transition")]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Transition {
    /// Source scene name.
    pub from: String,
    /// Destination scene name.
    pub to: String,
    /// Condition that fires the transition.
    pub trigger: Trigger,
}

/// What causes a [`Transition`] to fire.
#[note("game-trigger")]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Trigger {
    /// Fires when the given key is pressed.
    Key(Key),
    /// Fires after `f64` seconds in the source scene.
    Timer(f64),
    /// Fires when the named condition handler returns `true`.
    Condition(String),
}

/// Closed set of keys supported by `.crawflow` games.
#[note("game-key")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Key {
    Space,
    Enter,
    Escape,
    Up,
    Down,
    Left,
    Right,
    W,
    S,
    A,
    D,
}

impl Key {
    /// Returns the Rust variant name as a static string.
    #[note("game-key-variant-name")]
    pub const fn variant_name(self) -> &'static str {
        match self {
            Self::Space => "Space",
            Self::Enter => "Enter",
            Self::Escape => "Escape",
            Self::Up => "Up",
            Self::Down => "Down",
            Self::Left => "Left",
            Self::Right => "Right",
            Self::W => "W",
            Self::S => "S",
            Self::A => "A",
            Self::D => "D",
        }
    }
}
