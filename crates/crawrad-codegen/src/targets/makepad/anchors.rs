//! **Where each control is, while the app runs**, in the Makepad target: its
//! `left`, `top`, `width` and `height`, which the user's code may change and
//! which follow the window and the container by the `Anchors`.
//!
//! The DSL draws each control at its design rect. What the generated
//! `place_controls` does over it is in `crawrad_runtime_makepad::bounds`: here
//! are the table it reads and one arm for each control.
//!
//! `Align` is spent as the anchors it implies, as in the egui target: the
//! designer already laid the rect out, and what the alignment adds over it is
//! which edges follow.

use super::components;
use super::layout::has_widget;
use crate::{Erro, identificador};
use crawrad_ir::{Document, Node};
use crawrad_note::note;
use crawrad_registry::Registry;
use std::fmt::Write as _;

/// The parts of the generated screen that place its controls.
#[derive(Debug, Default)]
pub struct Placing {
    /// The table of what was designed.
    pub table: String,
    /// The fields of `App`.
    pub field: String,
    /// The answer to the window's new size.
    pub handle: String,
    /// The method that places the controls.
    pub method: String,
    /// The call to it that opens the sync.
    pub sync: String,
}

/// Whether the generated struct of `class` has the box of its control.
pub fn has_box(reg: &Registry, class: &str) -> bool {
    has_widget(reg, class)
        && class != "TabSheet"
        && components::struct_of(reg.effective_class(class))
            .is_some_and(|code| code.contains(&components::opening(reg.effective_class(class))))
}

#[note("targets-makepad-anchors-anchors-call")]
pub fn anchors_call(
    reg: &Registry,
    doc: &Document,
    synced: &[&Node],
    needs_sync: bool,
) -> Result<Placing, Erro> {
    let Some(form) = doc.node(&doc.root).and_then(|r| r.rect()) else {
        return Ok(Placing::default());
    };
    // A page fills the body of its PageControl, which is placed with it.
    // Parents come first: what they hold follows them.
    let placed: Vec<&Node> = doc
        .in_paint_order()
        .iter()
        .filter_map(|id| synced.iter().find(|n| n.id == *id).copied())
        .filter(|n| has_widget(reg, &n.class) && n.class != "TabSheet" && n.rect().is_some())
        .collect();
    if placed.is_empty() {
        return Ok(Placing::default());
    }
    let (mut designed, mut boxes, mut arms) = (String::new(), String::new(), String::new());
    let mut needs_sync = needs_sync;
    for (index, n) in placed.iter().enumerate() {
        let Some(r) = n.rect() else { continue };
        let f = identificador(n.name())?;
        let (parent, held) = match holder(doc, n, &placed) {
            Holder::Form => ("None".to_string(), true),
            Holder::Control(at) => (format!("Some({at})"), true),
            Holder::Fixed => ("None".to_string(), false),
        };
        let anchors = if held {
            crate::targets::egui::layout::ancoras(n)
        } else {
            STILL.to_string()
        };
        let _ = writeln!(
            designed,
            "    // {f}\n    Designed {{ parent: {parent}, bounds: [{:.1}, {:.1}, {:.1}, {:.1}], anchors: {anchors} }},",
            r.x, r.y, r.w, r.h
        );
        let own = has_box(reg, &n.class);
        if own {
            let _ = writeln!(
                boxes,
                "            [self.form.{f}.left, self.form.{f}.top, self.form.{f}.width, self.form.{f}.height],"
            );
        } else {
            let _ = writeln!(
                boxes,
                "            self.crawrad_places.last({index}, &CRAWRAD_DESIGNED),"
            );
        }
        needs_sync |= n.class == "PaintBox" || n.class == "Splitter";
        let _ = writeln!(arms, "                {index} => {{");
        if own {
            let _ = writeln!(
                arms,
                "                    [self.form.{f}.left, self.form.{f}.top, self.form.{f}.width, self.form.{f}.height] = now;"
            );
        }
        let mut place = |widget: &str, now: &str| {
            let _ = writeln!(
                arms,
                "                    place(cx, &self.ui.widget(id!({widget})), {now});"
            );
        };
        place(&f, "now");
        let effective = reg.effective_class(&n.class);
        if components::needs_dim_overlay(effective)
            && components::has_enabled_field(effective)
            && !super::layout::is_inside_container(doc, reg, &n.id)
        {
            // The grey-out layer covers the control wherever it went
            place(&format!("{f}_dim"), "now");
        }
        if effective == "PageControl" {
            // Its strip and its pages have a height of their own
            let bottom = crawrad_registry::tabs_at_bottom(n);
            let strip = crawrad_registry::TAB_STRIP_HEIGHT;
            if components::tab_bar::links_page_control(doc, &n.id) {
                place(&format!("{f}.pages_body"), "[0.0, 0.0, now[2], now[3]]");
            } else {
                let top = crawrad_registry::pages_top(bottom);
                let body = format!("[0.0, {top:.1}, now[2], now[3] - {strip:.1}]");
                place(&format!("{f}.pages_body"), &body);
                if bottom {
                    let foot = format!("[0.0, now[3] - {strip:.1}, now[2], {strip:.1}]");
                    place(&format!("{f}.tabs_header"), &foot);
                }
            }
        }
        if n.class == "SpeedButton" || n.class == "BitBtn" {
            // Centred when there is no caption beside it (#406).
            let caption = if n.class == "BitBtn" {
                components::bit_btn::bit_btn_caption_and_modal_result(n).0
            } else {
                super::layout::text(n)
            };
            let _ = writeln!(
                arms,
                "                    crawrad_runtime_makepad::bounds::place_glyph(cx, &self.ui.widget(id!({f}_glyph)), now, {});",
                caption.is_empty()
            );
        }
        arms.push_str("                }\n");
    }
    let count = placed.len();
    // A `match` with a single arm is what an `if` is for
    let which = if count == 1 {
        arms.replacen("0 => {", "if moved == 0 {", 1)
            .replace("\n    ", "\n")
            .replacen("    ", "", 1)
    } else {
        format!(
            "            match moved {{\n{arms}\
             \x20               _ => {{}}\n\
             \x20           }}\n"
        )
    };
    let after = if needs_sync {
        "self.sync_ui(cx)"
    } else {
        "self.place_controls(cx)"
    };
    Ok(Placing {
        table: format!(
            "/// Where the design puts each control in its parent, and the edges it holds.\n\
             const CRAWRAD_DESIGNED: [Designed; {count}] = [\n{designed}];\n\n"
        ),
        field: "    #[rust]\n    pub crawrad_places: Bounds,\n".to_string(),
        handle: format!(
            "        // The form's controls follow the window by their Anchors.\n\
             \x20       if let Event::WindowGeomChange(e) = event {{\n\
             \x20           let caption = self.ui.view(id!(caption_bar)).visible();\n\
             \x20           let size = crawrad_runtime_makepad::anchors::on_screen(&e.new_geom);\n\
             \x20           self.crawrad_places.form_grew(crawrad_runtime_makepad::anchors::grown(size, caption, dvec2({:.1}, {:.1})));\n\
             \x20           {after};\n\
             \x20           self.ui.redraw(cx);\n\
             \x20       }}\n",
            form.w, form.h
        ),
        method: format!(
            "\x20   /// Puts each control where its `left`, `top`, `width` and `height` say,\n\
             \x20   /// after they followed the window and the control that holds them.\n\
             \x20   fn place_controls(&mut self, cx: &mut Cx) {{\n\
             \x20       let mut boxes = [\n{boxes}        ];\n\
             \x20       for moved in self.crawrad_places.follow(&mut boxes, &CRAWRAD_DESIGNED) {{\n\
             \x20           let now = boxes[moved];\n\
             {which}\
             \x20       }}\n\
             \x20   }}\n"
        ),
        sync: "        self.place_controls(cx);\n".to_string(),
    })
}

/// What a control follows.
enum Holder {
    Form,
    /// The control of this number.
    Control(usize),
    /// Something that puts it where it wants, or whose size is not known.
    Fixed,
}

const STILL: &str = "Anchors { left: true, top: true, right: false, bottom: false }";

fn holder(doc: &Document, n: &Node, placed: &[&Node]) -> Holder {
    let mut above = doc.parent_of(&n.id);
    // A page is as large as its PageControl lets it be
    while let Some(page) = above.and_then(|id| doc.node(id)) {
        if page.class != "TabSheet" {
            break;
        }
        above = doc.parent_of(&page.id);
    }
    match above {
        Some(id) if *id == doc.root => Holder::Form,
        Some(id) => match placed.iter().position(|one| one.id == *id) {
            // A bar puts its own buttons in a row
            Some(at) if placed[at].class != "ToolBar" => Holder::Control(at),
            _ => Holder::Fixed,
        },
        None => Holder::Form,
    }
}

#[cfg(test)]
#[path = "../../test/makepad_anchors/test.rs"]
mod tests;
