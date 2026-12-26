//! **What an event tells its handler**: the keyboard, the mouse and their
//! modifiers, one type for every form of the application. A function that takes
//! a `KeyEvent` serves two forms, as one that draws on a `Canvas` does.

pub use crate::touch::SwipeDirection;
pub use crawrad_component::pieces::Key;

/// What is held down when an event comes: the keys (Shift, Ctrl, Alt) and, in a Makepad
/// project, the mouse buttons.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShiftState {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    /// The left mouse button.
    pub left: bool,
    /// The right mouse button.
    pub right: bool,
    /// The middle mouse button.
    pub middle: bool,
}

/// Mouse buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

/// Payload for mouse button events (`OnMouseDown`, `OnMouseUp`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MouseEvent {
    pub button: MouseButton,
    pub x: f32,
    pub y: f32,
    pub shift: ShiftState,
}

/// Payload for mouse movement (`OnMouseMove`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MouseMoveEvent {
    pub x: f32,
    pub y: f32,
    pub shift: ShiftState,
}

/// Payload for the mouse wheel (`OnMouseWheel`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MouseWheelEvent {
    /// How far it turned: 120 for each notch, more than zero when it turned
    /// away from the user (up) and less when it turned towards them (down).
    /// A trackpad gives smaller steps.
    pub wheel_delta: i32,
    pub x: f32,
    pub y: f32,
    pub shift: ShiftState,
}

/// Payload for physical key events (`OnKeyDown`, `OnKeyUp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEvent {
    pub key: Key,
    pub shift: ShiftState,
}

/// Payload for mouse activation events (`OnMouseActivate`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MouseActivateEvent {
    pub button: MouseButton,
    pub shift: ShiftState,
    pub x: f32,
    pub y: f32,
    pub hit_test: i32,
}
