//! The class icon strip texture for the Makepad shell.
//!
//! Uploads the strip `crawrad_project::icon_strip` rasterizes on the CPU as one
//! horizontal texture, cached by DPI and by the set of third-party icons.

use crawrad_ir::icon::IconStep;
use crawrad_note::note;
use crawrad_project::icon_strip::{IconCells, extra_icons, strip_pixels};
use crawrad_project::icons::Chrome;
use makepad_widgets::*;

use super::IdeApp;

#[derive(Default)]
pub(crate) struct ClassIconStrip {
    side: u32,
    cells: IconCells,
    texture: Option<Texture>,
}

impl ClassIconStrip {
    #[note("ide-app-class-icon-strip-classiconstrip-texture")]
    pub(crate) fn texture(
        &mut self,
        cx: &mut Cx,
        dpi: f64,
        extra: Vec<(String, Vec<IconStep>)>,
    ) -> Texture {
        // CELL and not GRID: the grid is the space the drawings are
        // authored in, this is how many pixels a cell is rasterised at. An
        // icon drawn at 20 px out of a 16 px cell is a blurred icon.
        let side = ((crawrad_ir::icon::CELL as f64) * dpi).round().max(1.0) as u32;
        if side != self.side || self.cells.extra() != extra.as_slice() || self.texture.is_none() {
            let (width, height, buf) = strip_pixels(side, &extra);
            let texture = Texture::new_with_format(
                cx,
                TextureFormat::VecBGRAu8_32 {
                    width,
                    height,
                    data: Some(buf),
                    updated: TextureUpdated::Full,
                },
            );
            self.side = side;
            self.cells = IconCells::new(extra);
            self.texture = Some(texture);
        }
        self.texture.clone().expect("texture was initialized above")
    }

    #[note("ide-app-class-icon-strip-classiconstrip-cells")]
    pub(crate) fn cells(&self) -> &IconCells {
        &self.cells
    }
}

impl super::IdeApp {
    #[note("ide-app-class-icon-strip-ideapp-class-icon-texture")]
    pub(super) fn class_icon_texture(&mut self, cx: &mut Cx) -> Texture {
        let window = self.window_id(cx);
        let dpi = cx.windows[window].window_geom.dpi_factor;
        let dpi = if dpi > 0.0 { dpi } else { 1.0 };
        let extra = self
            .designer
            .registry
            .as_deref()
            .map(extra_icons)
            .unwrap_or_default();
        self.class_icon_strip.texture(cx, dpi, extra)
    }
}

impl IdeApp {
    /// **Draws a chrome role into the view at `path`** (#181).
    ///
    /// The chrome icons ride in the same strip as the class icons, in a block
    /// of their own, so this is the class-icon shader pointed at a different
    /// cell -- no second texture, no second upload.
    #[note("ide-app-class-icon-strip-ideapp-write-chrome-icon")]
    pub(super) fn write_chrome_icon(&mut self, cx: &mut Cx, path: &[LiveId], role: Chrome) {
        let view = self.ui.view(path);
        self.paint_chrome_icon(cx, &view, role);
    }

    /// The same, into a view already in hand -- a row of a list, a panel of
    /// the dock -- which `self.ui` cannot reach by path.
    #[note("ide-app-class-icon-strip-ideapp-paint-chrome-icon")]
    pub(super) fn paint_chrome_icon(&mut self, cx: &mut Cx, view: &ViewRef, role: Chrome) {
        let brush = self.chrome_brush(cx);
        chrome_into(cx, view, role, &brush);
    }

    /// The strip and how many cells it holds, for a draw loop that has to
    /// take them BEFORE it starts -- a closure over the rows cannot borrow
    /// `self` again to ask.
    #[note("ide-app-class-icon-strip-ideapp-chrome-brush")]
    pub(super) fn chrome_brush(&mut self, cx: &mut Cx) -> (Texture, f64) {
        let strip = self.class_icon_texture(cx);
        let count = self.class_icon_strip.cells().count();
        (strip, count)
    }
}

/// **Paints a chrome role into `view`**, given the strip and its cell count.
///
/// The one place the shader's three values are written. Both callers exist
/// for a reason: a method when `self` is at hand, and this when a draw loop
/// already borrows it (#181).
#[note("ide-app-class-icon-strip-chrome-into")]
pub(super) fn chrome_into(cx: &mut Cx, view: &ViewRef, role: Chrome, brush: &(Texture, f64)) {
    let kind = crawrad_project::icon_strip::chrome_kind(role);
    let count = brush.1;
    view.apply_over(cx, live! { draw_bg: { kind: (kind), count: (count) } });
    view.set_texture(0, &brush.0);
}

/// **The chrome role a row icon is** (#194).
///
/// The Inspector's four row icons were code points of a second font set.
/// They are names now, and this is where the two catalogues meet: the IDE
/// is the only crate that sees both, because `crawrad-project` (where
/// `Chrome` lives) depends on `crawrad-actions`, which depends on the
/// designer -- pointing at `Chrome` from there would close a cycle.
#[note("ide-app-class-icon-strip-chrome-of-row")]
pub(super) fn chrome_of_row(icon: crawrad_designer::inspector_icon::RowIcon) -> Chrome {
    use crawrad_designer::inspector_icon::RowIcon;
    match icon {
        RowIcon::FoldClosed => Chrome::ChevronRight,
        RowIcon::FoldOpen => Chrome::ChevronDown,
        RowIcon::OpenEditor => Chrome::NewFile,
        RowIcon::Clear => Chrome::ClearChat,
    }
}

/// **Draws a role into `view`, or hides it when there is none** (#194).
///
/// Five places had this written out: a chevron that is only there while a
/// row has a branch, a mark that is only there while a menu row has one.
/// Hiding is how "nothing" is said now -- the label version wrote an empty
/// string into the same slot, which is a space the layout still paid for.
#[note("ide-app-class-icon-strip-chrome-or-hide")]
pub(super) fn chrome_or_hide(
    cx: &mut Cx,
    view: &ViewRef,
    role: Option<Chrome>,
    brush: &(Texture, f64),
) {
    view.set_visible(cx, role.is_some());
    if let Some(role) = role {
        chrome_into(cx, view, role, brush);
    }
}

/// **Draws a role into the icon of a button that lives inside `item`.**
///
/// The path from an item to its drawing (`<button>.icone.glyph`) was
/// written out at every call: the Explorer's header, the chat's header,
/// the debugger's bar. One place knows it now (#194).
#[note("ide-app-class-icon-strip-chrome-on-button")]
pub(super) fn chrome_on_button(
    cx: &mut Cx,
    item: &WidgetRef,
    button: &[LiveId],
    role: Chrome,
    brush: &(Texture, f64),
) {
    chrome_into(cx, &item.widget(button).view(id!(icone.glyph)), role, brush);
}
