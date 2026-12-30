//! A canvas component's contract — **one file per class**.
//!
//! The house rule (`CONTRIBUTING.md`, *Makepad component rules*) forbids a monolithic
//! `match` block over classes: every component settles its own cycle in
//! `src/componentes/<class>.rs` and hands the result back to the canvas. This
//! file is only the contract; the catalogue of whoever honours it is in
//! [`super::DESENHOS`](crate::components).
//!
//! What the component RECEIVES comes already resolved, and that is on purpose:
//!
//! - the [`Brush`] already carries the frame's [`crate::Transformacao`] — the
//!   component never adds an origin nor multiplies a scale (ADR 0019);
//! - the [`Scene`] gives read access to the neighbours, for the sake of the
//!   `PageControl`, which needs the captions of its own pages.
//!
//! What the component does NOT do, and may not start doing (ADR 0027 §3):
//! hit-test, selection decisions, resize arithmetic and writing to the document.
//! The one that decides is `crawrad-designer`, which is headless and has 155 tests.

use std::collections::BTreeMap;

use crawrad_ir::{NodeId, Rect as RectIr, Value};
use makepad_widgets::Rect;

use crate::MakepadCtl;
use crate::canvas::{Brush, ContentLine};
use crate::components::comum::*;
use crawrad_note::note;

#[note("components-drawing-text-color")]
pub fn text_color(c: &MakepadCtl) -> [f32; 4] {
    if c.enabled {
        MAKEPAD_TEXT
    } else {
        MAKEPAD_TEXT_DIM
    }
}

#[note("components-drawing-own-color")]
pub fn own_color(c: &MakepadCtl) -> Option<[f32; 4]> {
    if matches!(c.props.get("parent_color"), Some(Value::Bool(false))) {
        color_of(c, "color")
    } else {
        None
    }
}

/// What a control fills itself with: the colour chosen for it, or the theme's.
pub fn fill_of(c: &MakepadCtl, theme: [f32; 4]) -> [f32; 4] {
    own_color(c).unwrap_or(theme)
}

#[note("components-drawing-color-of")]
pub fn color_of(c: &MakepadCtl, key: &str) -> Option<[f32; 4]> {
    match c.props.get(key) {
        Some(Value::Color(own)) if own.a > 0 => {
            Some([own.r, own.g, own.b, own.a].map(|channel| f32::from(channel) / 255.0))
        }
        _ => None,
    }
}

#[note("components-drawing-measure-of")]
pub fn measure_of(c: &MakepadCtl, key: &str, default: i64) -> f32 {
    match c.props.get(key) {
        Some(Value::Int(i)) => (*i).max(0) as f32,
        _ => default.max(0) as f32,
    }
}

#[note("components-drawing-scene")]
pub struct Scene<'a> {
    todos: &'a BTreeMap<NodeId, MakepadCtl>,
    paper: [f32; 4],
}

impl<'a> Scene<'a> {
    #[note("components-drawing-scene-new")]
    pub fn new(todos: &'a BTreeMap<NodeId, MakepadCtl>) -> Self {
        Self {
            todos,
            paper: MAKEPAD_PAPER,
        }
    }

    /// The same scene on a form of the colour `paper`.
    pub fn on_paper(mut self, paper: [f32; 4]) -> Self {
        self.paper = paper;
        self
    }

    #[note("components-drawing-scene-ctl")]
    pub fn ctl(&self, id: &str) -> Option<&'a MakepadCtl> {
        self.todos.get(id)
    }

    #[note("components-drawing-scene-find")]
    pub fn find(&self, name_or_id: &str) -> Option<&'a MakepadCtl> {
        self.todos
            .get(name_or_id)
            .or_else(|| self.todos.values().find(|c| c.name == name_or_id))
    }

    /// The controls drawn as a badge: the ones with no picture of their own.
    pub fn badges(&self) -> impl Iterator<Item = &'a MakepadCtl> + '_ {
        let badge = |c: &&MakepadCtl| !crate::components::e_visual(&c.class);
        self.todos.values().filter(badge)
    }

    #[note("components-drawing-scene-children")]
    pub fn children<'b>(&'b self, c: &'b MakepadCtl) -> impl Iterator<Item = &'a MakepadCtl> + 'b {
        c.children.iter().filter_map(|f| self.todos.get(f))
    }

    /// **What is painted BEHIND this control** (#33).
    ///
    /// The nearest ancestor that fills its own rectangle wins; when none does,
    /// it is the form's paper. The same rule the generator applies to the
    /// document (`targets::makepad::form::background_behind`), asked of the
    /// scene instead — and the answer is a DIFFERENT colour on purpose: the
    /// canvas paints its paper `MAKEPAD_PAPER` where the generated app paints
    /// `#242424`. What the two sides share is the geometry, not the palette;
    /// each has to be right in its own world, because this colour is what
    /// CUTS the field's border behind a floating label.
    ///
    /// # Its limit, declared
    ///
    /// Only the classes that fill a rectangle on this canvas are listed, and a
    /// container that paints nothing (`GroupBox`, `TabSheet`) correctly lets
    /// the walk carry on past it. A container that starts filling has to be
    /// added here, and the cost of forgetting is a patch of the wrong colour
    /// on one field — visible at a glance, which is why this is a list and not
    /// a guess.
    #[note("components-drawing-scene-fill-behind")]
    pub fn fill_behind(&self, c: &MakepadCtl) -> [f32; 4] {
        let mut id = c.base.parent.clone();
        // The same 64 of `Document::ancestors`: a corrupted tree with a cycle
        // must not freeze the designer.
        for _ in 0..64 {
            let Some(parent) = self.todos.get(&id) else {
                break;
            };
            // **Each class answers for itself** (`fills_background`), and that
            // is not a style preference here: a list of class names in this
            // file is what `the_per_component_file_answers_only_for_its_own_class`
            // refused, and the refusal was right -- a new container that
            // painted a background would have had to remember a list it does
            // not own.
            if let Some(fill) = crate::components::desenho_de(&parent.class).fills_background() {
                return own_color(parent).unwrap_or(fill);
            }
            id = parent.base.parent.clone();
        }
        self.paper
    }

    #[note("components-drawing-scene-children-of-class")]
    pub fn children_of_class<'b>(
        &'b self,
        c: &'b MakepadCtl,
        class: &'b str,
    ) -> impl Iterator<Item = &'a MakepadCtl> + 'b {
        self.children(c).filter(move |f| f.class == class)
    }
}

#[note("components-drawing-componentdrawing")]
pub trait ComponentDrawing: Sync {
    #[note("components-drawing-componentdrawing-class-name")]
    fn class_name(&self) -> &'static str;

    #[note("components-drawing-componentdrawing-visual")]
    fn visual(&self) -> bool {
        true
    }

    #[note("components-drawing-componentdrawing-drawn-by-owner")]
    fn drawn_by_owner(&self) -> Option<&'static str> {
        None
    }

    #[note("components-drawing-componentdrawing-lines")]
    fn lines(&self, _c: &MakepadCtl) -> Vec<ContentLine> {
        Vec::new()
    }

    #[note("components-drawing-componentdrawing-draw")]
    fn draw(&self, p: &mut Brush, c: &MakepadCtl, r: Rect, scene: &Scene);

    /// The size the app's widget writes in when nobody chose a font, for a
    /// class that does not write in the theme's.
    fn own_points(&self) -> Option<f32> {
        None
    }

    #[note("components-drawing-componentdrawing-clips-to-own-box")]
    fn clips_to_own_box(&self) -> bool {
        true
    }

    /// **The colour this class fills its own rectangle with**, if it fills one.
    ///
    /// `None` -- the default -- means the class paints no background behind its
    /// children, so whatever is behind IT shows through: `GroupBox` draws a
    /// frame and nothing else, and that is why a panel's colour reaches a
    /// control inside a group box on the panel.
    ///
    /// # Why the class answers, instead of a list somewhere
    ///
    /// The floating label of #33 needs to know what colour is behind a field,
    /// to cut the field's border in that colour. The first version asked a
    /// list of class names inside [`Scene::fill_behind`], and
    /// `the_per_component_file_answers_only_for_its_own_class` refused it --
    /// rightly: a container that starts filling its rectangle would have had
    /// to remember to edit a list in another file. Here it declares it where
    /// it draws it, one line away from the call that paints it.
    #[note("components-drawing-componentdrawing-fills-background")]
    fn fills_background(&self) -> Option<[f32; 4]> {
        None
    }

    /// **How far above its own box this class draws, in px** (#33).
    ///
    /// Zero for everything but the boxed fields, whose floating label
    /// sits ON the top border and so half outside the rectangle. The clip of
    /// the box's own content ([`crate::canvas::content_clip_of`]) grows by
    /// this much, and only upward: a field goes on cutting its content at its
    /// sides and at its foot, which is what makes a narrow field look narrow.
    ///
    /// It takes the font in POINTS because the label's size is 75 % of the
    /// field's text, and the field may be inheriting that from the form.
    #[note("components-drawing-componentdrawing-overhang-top")]
    fn overhang_top(&self, c: &MakepadCtl, points: f32) -> f32 {
        if !self.carries_floating_label() {
            return 0.0;
        }
        crate::components::edit::label_overhang(c, points, &self.shown_text(c))
    }

    /// **Does this class carry the floating label of #33?**
    ///
    /// The switch is here, and not a list of class names somewhere, because
    /// it has to say the same thing as the GENERATOR: a class that paints a
    /// label the application will not show makes the canvas lie (#582), and
    /// one that paints it and answers `false` has it cut at the box's edge.
    #[note("components-drawing-componentdrawing-carries-floating-label")]
    fn carries_floating_label(&self) -> bool {
        false
    }

    /// **The text this class SHOWS**, which is not always `c.text`.
    ///
    /// A `MaskEdit` shows its mask's placeholders over an empty value; a
    /// `DateTimePicker` shows a formatted date and keeps nothing in `text` at
    /// all. Whether the label floats, and how much room the clip has to give
    /// it, are decided from this one answer — computing it twice is exactly
    /// how the label came to be cut in half on 06/12/2026.
    #[note("components-drawing-componentdrawing-shown-text")]
    fn shown_text(&self, c: &MakepadCtl) -> String {
        c.text.clone()
    }

    #[note("components-drawing-componentdrawing-draws-over-children")]
    fn draws_over_children(&self) -> bool {
        false
    }

    #[note("components-drawing-componentdrawing-draw-over")]
    fn draw_over(&self, _p: &mut Brush, _c: &MakepadCtl, _r: Rect, _scene: &Scene) {}

    #[note("components-drawing-componentdrawing-draw-form-strip")]
    fn draw_form_strip(
        &self,
        _p: &mut Brush,
        _c: &MakepadCtl,
        _form: RectIr,
        _scene: &Scene,
    ) -> bool {
        false
    }
}
