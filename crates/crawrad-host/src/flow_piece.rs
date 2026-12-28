//! What `flow.add_entity` and `flow.set_entity` take, and how a piece is described.

use crawrad_game::{Entity, FIELD_HEIGHT, FIELD_WIDTH, Rect, Visual};
use crawrad_note::note;
use serde_json::{Value, json};

const TEXT_SIZE: f64 = 32.0;

/// The Toolbox while a scene is open: the class of the icon, and the name.
#[note("flow-piece-toolbox")]
pub const TOOLBOX: [(&str, &str); 2] = [("Shape", "Box"), ("Label", "Text")];

/// A new piece of `kind`, in the middle of the field.
///
/// # Errors
/// Returns an error if `kind` is not `box` or `text`.
#[note("flow-piece-of-kind")]
pub fn of_kind(kind: &str) -> Result<Entity, String> {
    let (w, h, visual) = match kind {
        "box" => (
            80.0,
            80.0,
            Visual::Box {
                color: "#ff8a3d".to_string(),
            },
        ),
        "text" => {
            let text = "Text".to_string();
            let color = "#ffffff".to_string();
            (
                200.0,
                40.0,
                Visual::Text {
                    text,
                    size: TEXT_SIZE,
                    color,
                },
            )
        }
        _ => return Err(format!("`kind` must be `box` or `text` — it is `{kind}`")),
    };
    Ok(Entity {
        name: String::new(),
        rect: Rect {
            x: (FIELD_WIDTH - w) / 2.0,
            y: (FIELD_HEIGHT - h) / 2.0,
            w,
            h,
        },
        visual,
        collides: false,
    })
}

/// `piece` with what `args` says of its place, its look and `collides`.
///
/// # Errors
/// Returns an error if a value is of another type, or a box is given `text` or `size`.
#[note("flow-piece-with")]
pub fn with(mut piece: Entity, args: &Value) -> Result<Entity, String> {
    let r = &mut piece.rect;
    for (key, slot) in [
        ("x", &mut r.x),
        ("y", &mut r.y),
        ("w", &mut r.w),
        ("h", &mut r.h),
    ] {
        if let Some(v) = number(args, key)? {
            *slot = v;
        }
    }
    if let Some(v) = given(args, "collides") {
        piece.collides = v.as_bool().ok_or("`collides` must be true or false")?;
    }
    let (says, letters) = (string(args, "text")?, number(args, "size")?);
    let color = match &mut piece.visual {
        Visual::Text { text, size, color } => {
            if let Some(v) = says {
                *text = v;
            }
            *size = letters.unwrap_or(*size);
            color
        }
        Visual::Box { .. } if says.is_some() || letters.is_some() => {
            return Err("a box has no `text` and no `size` — add a piece of kind `text`".into());
        }
        Visual::Box { color } => color,
    };
    if let Some(v) = string(args, "color")? {
        *color = v;
    }
    Ok(piece)
}

/// `piece` with one thing written in the Inspector: `what` is its name in a tool.
///
/// # Errors
/// Returns an error if a number is not one, or the piece has no such thing.
#[note("flow-piece-said")]
pub fn said(mut piece: Entity, what: &str, to: &str) -> Result<Entity, String> {
    let to = to.trim();
    let value = match what {
        "name" => {
            piece.name = to.to_string();
            return Ok(piece);
        }
        "text" | "color" => json!(to),
        "collides" => json!(to == "true"),
        _ => {
            let number = to.replace(',', ".").parse::<f64>().ok();
            json!(number.ok_or_else(|| format!("`{to}` is not a number"))?)
        }
    };
    with(piece, &json!({ what: value }))
}

/// A piece as `view.get_flow` shows it, with the same names its tools take.
#[note("flow-piece-describe")]
pub fn describe(piece: &Entity) -> Value {
    let r = &piece.rect;
    let mut out = json!({
        "name": piece.name, "x": r.x, "y": r.y, "w": r.w, "h": r.h, "collides": piece.collides,
    });
    match &piece.visual {
        Visual::Box { color } => {
            out["kind"] = json!("box");
            out["color"] = json!(color);
        }
        Visual::Text { text, size, color } => {
            out["kind"] = json!("text");
            out["color"] = json!(color);
            out["text"] = json!(text);
            out["size"] = json!(size);
        }
    }
    out
}

fn given<'a>(args: &'a Value, key: &str) -> Option<&'a Value> {
    args.get(key).filter(|v| !v.is_null())
}

fn number(args: &Value, key: &str) -> Result<Option<f64>, String> {
    given(args, key)
        .map(|v| {
            v.as_f64()
                .ok_or_else(|| format!("`{key}` must be a number"))
        })
        .transpose()
}

fn string(args: &Value, key: &str) -> Result<Option<String>, String> {
    given(args, key)
        .map(|v| {
            v.as_str()
                .map(str::to_string)
                .ok_or_else(|| format!("`{key}` must be a string"))
        })
        .transpose()
}
