//! Makepad component implementation for `TrackBar`.
//!
//! A real slider: the emitted widget follows `makepad.look`
//! (`SliderMinimal`, `Slider` or `SliderRound`) with the TrackBar's range,
//! whole steps and its orientation. The sync moves it to the form's `position`;
//! dragging it writes the position back and calls `OnChange`
//! (`SliderRef::slided`, `:2894`). It used to be a painted bar that never moved.

use super::codegen::{AppState, MakepadComponentCodegen};
use crate::identificador;
use crate::targets::makepad::layout;
use crate::targets::makepad::state;
use crawrad_ir::{Document, Node, Value};

#[crawrad_note::note("targets-makepad-components-track-bar-int")]
fn int(node: &Node, key: &str, default: i64) -> i64 {
    match node.props.get(key) {
        Some(Value::Int(i)) => *i,
        _ => default,
    }
}

pub struct TrackBarCodegen;

impl MakepadComponentCodegen for TrackBarCodegen {
    fn class(&self) -> &'static str {
        "TrackBar"
    }

    fn struct_definition(&self) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("TrackBar").expect("TrackBar desc");
        let fields = state::fields_of(desc);
        let body = crate::targets::makepad::state::struct_lines(&fields);
        format!("#[derive(Debug, Clone, Default)]\npub struct TrackBar {{\n{body}\n}}\n")
    }

    fn emit_default(&self, node: &Node) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("TrackBar").expect("TrackBar desc");
        let inits = state::inits_of(node, desc);
        let body = inits
            .iter()
            .map(|(n, v)| format!("{n}: {v}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!("TrackBar {{ {body} }}")
    }

    fn emit_sync(&self, _doc: &Document, _node: &Node, field: &str) -> String {
        let r = crawrad_registry::Registry::builtin();
        let desc = r.get("TrackBar").expect("TrackBar desc");
        let fields = state::fields_of(desc);
        if fields.is_empty() {
            return String::new();
        }
        // the orientation is the design's (the DSL); the range and the
        // position follow the form at run time, the range first so the
        // position lands inside it
        let reads = fields
            .iter()
            .filter(|(f, _)| f != "position" && f != "min" && f != "max")
            .map(|(f, _)| format!("&self.form.{field}.{f}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "        self.ui.slider(id!({field})).apply_over(cx, live! {{ min: (self.form.{field}.min as f64), max: (self.form.{field}.max as f64) }});\n\
             \x20       self.ui.slider(id!({field})).set_value(cx, self.form.{field}.position as f64);\n\
             \x20       let _ = ({reads});\n"
        )
    }

    fn emit_actions(
        &self,
        _doc: &Document,
        node: &Node,
        field: &str,
        _emitted: &[&Node],
    ) -> Result<String, crate::Erro> {
        // Only the hand moves the bar (`slid_by_hand`, #378): a number typed
        // into the hidden value box does not, and the next sync puts the
        // slider back on `position`. `OnChange` is told of a new position, not
        // of every pixel of a drag nor of a press on the thumb.
        let (before, on_change) = match layout::handler(node, "on_change") {
            Some(h) => (
                format!("            let before = self.form.{field}.position;\n"),
                format!(
                    "            if self.form.{field}.position != before {{\n\
                     \x20               self.form.{}();\n\
                     \x20           }}\n",
                    identificador(&h)?
                ),
            ),
            None => (String::new(), String::new()),
        };
        Ok(format!(
            "        if let Some(_val) = self.ui.slider(id!({field})).slid_by_hand(actions) {{\n\
             {before}\
             \x20           self.form.{field}.position = _val.round() as i64;\n\
             {on_change}\
             \x20       }}\n"
        ))
    }

    fn before_widgets(&self, node: &Node, field: &str) -> Option<String> {
        // half the thumb each look draws
        let ends = match widget_of(node) {
            "CrawradKnobSlider" => 8.0,
            "SliderRound" => 9.0,
            "Slider" => 10.0,
            _ => 0.0,
        };
        Some(format!(
            "        crawrad_runtime_makepad::slider::press_track(cx, event, &self.ui.slider(id!({field})), (self.form.{field}.min as f64, self.form.{field}.max as f64), {ends:.1});\n"
        ))
    }

    fn app_state(&self, _node: &Node, _field: &str) -> Result<Option<AppState>, crate::Erro> {
        Ok(Some(AppState {
            uses: "use crawrad_runtime_makepad::slider::SlidByHand;\n".to_string(),
            ..AppState::default()
        }))
    }

    fn emit_dsl(
        &self,
        _doc: &Document,
        _reg: &crawrad_registry::Registry,
        node: &Node,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> Result<String, crate::Erro> {
        let pos = layout::posicao(x, y);
        let name = identificador(node.name())?;
        let widget = widget_of(node);
        let (min, max) = (int(node, "min", 0), int(node, "max", 10));
        // the slider takes `f64`s: written as such, not as whole numbers. It has no
        // step: Makepad's rounds down twice and never gives some values (29 of 100),
        // and the position is rounded where it is taken (see `emit_actions`)
        let position = int(node, "position", min).clamp(min, max.max(min)) as f64;
        let (min, max) = (min as f64, max as f64);
        let vertical =
            matches!(node.props.get("orientation"), Some(Value::Enum(o)) if o == "Vertical");
        let axis = if vertical { "Vertical" } else { "Horizontal" };
        // `SliderRound` keeps 75 px on its left for a label the TrackBar
        // never has (`slider.rs:1141`): the pill takes the whole width
        let label = if widget == "SliderRound" {
            "\n                draw_bg: { label_size: 0.0 },"
        } else {
            ""
        };
        let accent = accent_lines(widget, vertical, crawrad_ir::accent_color(&node.props));
        // A TrackBar shows no value, as the classic one and Slint's do not
        // (#378): the slider's value box takes no room, draws nothing and
        // a number typed into it is not taken (see `emit_actions`).
        const NO_VALUE: &str = "text_input: { width: 0.0, height: 0.0, empty_text: \"\", \
             draw_text: { color: #0000, color_hover: #0000, color_focus: #0000, color_down: #0000, \
             color_disabled: #0000, color_empty: #0000, color_empty_hover: #0000 } }";
        Ok(format!(
            // The `<View>` carries the geometry and takes the visibility; the
            // slider keeps the component's own id. Makepad's sliders never
            // override `set_visible`, so a bare one goes on being painted
            // while already out of the focus chain.
            "            {name}_vis = <View> {{\n\
             \x20               width: Fit, height: Fit\n\
             \x20               {name} = <{widget}> {{\n\
             \x20                   {pos}\n\
             \x20                   width: {w}, height: {h},\n\
             \x20                   text: \"\", precision: 0,\n\
             \x20                   min: {min:.1}, max: {max:.1}, step: 0.0, default: {position:.1},\n\
             \x20                   axis: {axis},{label}\n\
             \x20                   {NO_VALUE}\n\
             {accent}\
             \x20               }}\n\
             \x20           }}\n"
        ))
    }
}

/// The slider of Makepad, or ours, that draws the look of the bar.
fn widget_of(node: &Node) -> &'static str {
    match node.props.get("makepad.look") {
        Some(Value::Enum(l) | Value::Str(l)) if l == "Box" => "Slider",
        Some(Value::Enum(l) | Value::Str(l)) if l == "Round" => "SliderRound",
        Some(Value::Enum(l) | Value::Str(l)) if l == "Knob" => "CrawradKnobSlider",
        _ => "SliderMinimal",
    }
}

/// The colour of the filled part, by the names each slider gives it.
fn accent_lines(widget: &str, vertical: bool, accent: Option<crawrad_ir::Color>) -> String {
    let mut says: Vec<String> = Vec::new();
    if widget == "CrawradKnobSlider" && vertical {
        says.push("upright: 1.0".to_string());
    }
    if let Some(color) = accent.map(super::mark::dsl) {
        let names: &[&str] = match widget {
            "CrawradKnobSlider" => &["accent"],
            "SliderRound" => &["val_color_1", "val_color_2"],
            _ => &["val_color"],
        };
        for name in names {
            says.push(format!("{name}: {color}"));
            if *name != "accent" {
                for state in ["hover", "focus", "drag"] {
                    says.push(format!("{name}_{state}: {color}"));
                }
            }
        }
    }
    if says.is_empty() {
        return String::new();
    }
    format!("                    draw_bg: {{ {} }}\n", says.join(", "))
}

#[cfg(test)]
#[path = "../../../test/track_bar_look/test.rs"]
mod tests;
