//! View widget for the Demos screen: the groups, the cards with their pictures, and the
//! demo picked. It only draws [`DemosParts`] and says what was pressed; the rules live in
//! `crawrad_project::demos_screen`.

use makepad_widgets::image_cache::ImageBuffer;
use makepad_widgets::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The screen's state as plain values, in the shape `crawrad_project` gives it: groups
/// `(name, count, shown)`, cards `(name, line, picture, picked)`, the demo picked `(name,
/// about, shows, runs on, picture)`, what to say with no card, the last line, whether it is
/// a refusal, and what the main button reads.
pub type DemosParts = (
    Vec<(String, usize, bool)>,
    Vec<(String, String, PathBuf, bool)>,
    Option<(String, String, Vec<String>, String, PathBuf)>,
    Option<String>,
    String,
    bool,
    &'static str,
);

/// User interaction emitted by [`DemosView`].
#[derive(Clone, Debug, DefaultNone, PartialEq)]
pub enum DemosAction {
    /// No action this frame.
    None,
    /// The search changed.
    Search(String),
    /// A group of the list was pressed.
    Group(usize),
    /// A card was pressed.
    Pick(usize),
    /// The folder changed.
    Folder(String),
    /// `…` was pressed.
    Browse,
    /// `See the source` was pressed.
    Source,
    /// `Open demo` was pressed.
    Open,
    /// `Try again` was pressed.
    Retry,
    /// `Cancel`, `×` or Escape.
    Close,
}

/// A picture read from the disk, on its way to the window; none when it is not there or is
/// broken. Makepad's own reading sizes a picture by its first bytes: that refuses a PNG, and
/// a broken JPEG takes the program down.
#[derive(Debug)]
struct PictureRead {
    path: PathBuf,
    edition: usize,
    image: RefCell<Option<ImageBuffer>>,
}

/// The picture in the file at `path`, by its name's extension.
fn read_picture(path: &Path) -> Option<ImageBuffer> {
    let bytes = std::fs::read(path).ok()?;
    match path.extension()?.to_str()? {
        "png" => ImageBuffer::from_png(&bytes).ok(),
        "jpg" | "jpeg" => ImageBuffer::from_jpg(&bytes).ok(),
        _ => None,
    }
}

/// The labels of what a demo shows, in the order they are filled.
const CHIPS: [&[LiveId]; 8] = [
    id!(chip_0),
    id!(chip_1),
    id!(chip_2),
    id!(chip_3),
    id!(chip_4),
    id!(chip_5),
    id!(chip_6),
    id!(chip_7),
];

/// The two cards of a row.
const SIDES: [&[LiveId]; 2] = [id!(left), id!(right)];

/// The width of the picture of the demo picked, and how high it can get.
const PICTURE: (f64, f64) = (330.0, 230.0);

live_design! {
    use link::shaders::*;
    use link::widgets::*;
    use link::theme::*;

    DemosLabel = <Label> {
        width: Fit, height: Fit, padding: 0.0,
        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 10.5 } color: #xaeb6bd }
        text: ""
    }
    DemosHeading = <Label> {
        width: Fit, height: Fit, padding: 0.0,
        margin: { top: 9.0, bottom: 2.0 },
        draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 9.75 } color: #xffffff }
    }
    DemosParagraph = <Label> {
        width: Fill, height: Fit, padding: 0.0,
        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 9.75, line_spacing: 1.2 } color: #xb8c0c7 }
        text: ""
    }

    // The radius here is half of what shows: Makepad's box doubles it
    DemosInput = <TextInput> {
        width: Fill, height: 34.0,
        padding: { left: 9.0, right: 9.0, top: 8.0, bottom: 7.0 },
        draw_bg: {
            border_radius: 2.5, border_size: 1.0,
            color: #x22282b, color_hover: #x22282b, color_focus: #x22282b, color_down: #x22282b, color_empty: #x22282b,
            border_color_1: #x555555, border_color_2: #x555555,
            border_color_1_hover: #x777777, border_color_2_hover: #x777777,
            border_color_1_empty: #x555555, border_color_2_empty: #x555555,
            border_color_1_focus: #xdd5a28, border_color_2_focus: #xdd5a28,
        }
        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 10.0 } color: #xffffff, color_empty: #x9999aa }
        empty_text: ""
    }

    DemosButton = <Button> {
        width: Fit, height: 36.0,
        padding: { left: 20.0, right: 20.0 },
        draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 10.5 } color: #xd5dbe0, color_hover: #xffffff, color_disabled: #x6d757b }
        draw_bg: {
            border_radius: 2.5, border_size: 1.0,
            color: #x22282b, color_hover: #x2f373b, color_down: #x1b2022, color_focus: #x22282b, color_disabled: #x22282b,
            border_color_1: #x555555, border_color_2: #x555555,
            border_color_1_hover: #x777777, border_color_2_hover: #x777777,
            border_color_1_disabled: #x3a4145, border_color_2_disabled: #x3a4145,
        }
    }
    DemosPrimaryButton = <DemosButton> {
        draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 10.5 } color: #xffffff }
        draw_bg: {
            color: #xdd5a28, color_hover: #xe86a39, color_down: #xc24c1f, color_focus: #xdd5a28, color_disabled: #x22282b,
            border_color_1: #xdd5a28, border_color_2: #xdd5a28,
            border_color_1_hover: #xe86a39, border_color_2_hover: #xe86a39,
        }
    }
    DemosCloseButton = <Button> {
        width: 24.0, height: 24.0, padding: 0.0, margin: 0.0, text: ""
        draw_bg: {
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                let c = self.rect_size * 0.5;
                sdf.move_to(c.x - 4.5, c.y - 4.5);
                sdf.line_to(c.x + 4.5, c.y + 4.5);
                sdf.move_to(c.x + 4.5, c.y - 4.5);
                sdf.line_to(c.x - 4.5, c.y + 4.5);
                sdf.stroke(mix(#xb8c0c7, #xffffff, self.hover), 1.2);
                return sdf.result;
            }
        }
    }
    // The press of a whole row or card, over what it draws
    DemosHitButton = <Button> {
        width: Fill, height: Fill, text: "", margin: 0.0
        draw_bg: { border_size: 0.0, border_radius: 2.5, color: #x00000000, color_hover: #xffffff0a, color_down: #xffffff14, color_focus: #x00000000 }
    }

    // A picture that fills its box from the top and is cut where it does not fit. Until it
    // is read, and when there is none, the box shows alone
    DemosPicture = <View> {
        width: Fill, height: 112.0,
        show_bg: true,
        draw_bg: {
            color: #x2f373b
            instance square_bottom: 1.0
            fn pixel(self) -> vec4 {
                let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                // Longer than what shows: the corners below fall out of the box
                sdf.box(0.0, 0.0, self.rect_size.x, self.rect_size.y + self.square_bottom * 16.0, 3.0);
                sdf.fill(self.color);
                return sdf.result;
            }
        }
        image = <Image> {
            width: Fill, height: Fill, fit: Stretch, visible: false
            draw_bg: {
                instance picture_aspect: 1.6
                instance square_bottom: 1.0
                fn at(self, pos: vec2) -> vec4 {
                    let mine = self.rect_size.x / max(self.rect_size.y, 1.0);
                    let wide = min(mine / self.picture_aspect, 1.0);
                    let high = min(self.picture_aspect / mine, 1.0);
                    let inside = clamp(pos, vec2(0.0, 0.0), vec2(1.0, 1.0));
                    return sample2d(self.image, vec2(0.5 + (inside.x - 0.5) * wide, inside.y * high)).xyzw;
                }
                fn row(self, y: float, tap: float) -> vec4 {
                    return self.at(vec2(self.pos.x - tap, y))
                        + self.at(vec2(self.pos.x, y))
                        + self.at(vec2(self.pos.x + tap, y));
                }
                fn pixel(self) -> vec4 {
                    // Nine samples spread over the screen pixel: one alone leaves a picture
                    // drawn this small with jagged letters
                    let tap = 1.0 / (3.0 * self.dpi_factor * max(self.rect_size, vec2(1.0, 1.0)));
                    let sum = self.row(self.pos.y - tap.y, tap.x)
                        + self.row(self.pos.y, tap.x)
                        + self.row(self.pos.y + tap.y, tap.x);
                    let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                    sdf.box(0.0, 0.0, self.rect_size.x, self.rect_size.y + self.square_bottom * 16.0, 3.0);
                    sdf.fill(vec4(sum.xyz / 9.0, 1.0));
                    return sdf.result;
                }
            }
        }
    }

    DemosGroupRow = <View> {
        width: Fill, height: 37.0, flow: Overlay, padding: { bottom: 2.0 },
        back = <RoundedView> {
            width: Fill, height: Fill,
            flow: Right, align: { y: 0.5 },
            padding: { left: 10.0, right: 10.0 },
            draw_bg: {
                border_radius: 2.0
                instance picked: 0.0
                color: #x22282b
                fn get_color(self) -> vec4 { return mix(self.color, #xdd5a28, self.picked); }
            }
            name = <DemosLabel> { draw_text: { instance picked: 0.0 fn get_color(self) -> vec4 { return mix(self.color, #xffffff, self.picked); } } }
            <View> { width: Fill, height: 1.0 }
            count = <DemosLabel> { draw_text: { instance picked: 0.0 fn get_color(self) -> vec4 { return mix(self.color, #xffffff, self.picked); } } }
        }
        hit = <DemosHitButton> {}
    }

    DemosCard = <View> {
        width: 299.0, height: 166.0, flow: Overlay,
        back = <RoundedView> {
            width: Fill, height: Fill, flow: Down, padding: 1.0,
            draw_bg: {
                border_radius: 3.0, border_size: 1.0
                instance picked: 0.0
                color: #x182234
                fn get_border_color(self) -> vec4 { return mix(#x182234, #xdd5a28, self.picked); }
            }
            picture = <DemosPicture> {}
            <View> {
                width: Fill, height: Fit, flow: Down, spacing: 2.0,
                padding: { left: 10.0, right: 10.0, top: 8.0, bottom: 8.0 },
                name = <Label> { width: Fill, height: Fit, padding: 0.0, draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 10.5 } color: #xffffff } }
                line = <Label> { width: Fill, height: Fit, padding: 0.0, draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 9.4 } color: #x98a2ab } }
            }
        }
        hit = <DemosHitButton> {}
    }

    DemosCardsRow = <View> {
        width: Fill, height: Fit, flow: Right, spacing: 12.0,
        padding: { bottom: 12.0 },
        left = <DemosCard> {}
        right = <DemosCard> {}
    }

    DemosChip = <RoundedView> {
        width: Fit, height: Fit,
        padding: { left: 8.0, right: 8.0, top: 4.0, bottom: 4.0 },
        margin: { top: 4.0, right: 4.0 },
        draw_bg: { color: #x2f373b, border_radius: 2.0 }
        label = <Label> { width: Fit, height: Fit, padding: 0.0, draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } color: #xd5dbe0 } }
    }

    pub DemosView = {{DemosView}} {
        width: 1180.0, height: 740.0,
        <RoundedView> {
            width: Fill, height: Fill, flow: Down,
            draw_bg: { color: #x22282b, border_color: #x3a4145, border_size: 1.0, border_radius: 4.0 }

            <View> {
                width: Fill, height: 38.0,
                flow: Right, align: { y: 0.5 }, spacing: 12.0,
                margin: { left: 1.0, right: 1.0, top: 1.0 },
                padding: { left: 14.0, right: 10.0 },
                show_bg: true,
                draw_bg: {
                    color: #x191d1f
                    fn pixel(self) -> vec4 {
                        let sdf = Sdf2d::viewport(self.pos * self.rect_size);
                        sdf.box(0.0, 0.0, self.rect_size.x, self.rect_size.y + 16.0, 3.5);
                        sdf.fill(self.color);
                        return sdf.result;
                    }
                }
                <Label> { width: Fit, height: Fit, padding: 0.0, draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 10.5 } color: #xffffff } text: "Demos" }
                <View> { width: Fill, height: 1.0 }
                dem_search = <DemosInput> {
                    width: 220.0, height: 28.0,
                    padding: { left: 8.0, right: 8.0, top: 5.0, bottom: 4.0 },
                    draw_bg: { color: #x191d1f, color_hover: #x191d1f, color_focus: #x191d1f, color_down: #x191d1f, color_empty: #x191d1f }
                    empty_text: "Search demos…"
                }
                dem_close = <DemosCloseButton> {}
            }

            <View> {
                width: Fill, height: Fill,
                flow: Right, spacing: 16.0, padding: 14.0,

                dem_groups = <PortalList> {
                    width: 180.0, height: Fill,
                    scroll_bar: <ScrollBar> {}
                    DemosGroupRow = <DemosGroupRow> {}
                }

                <View> {
                    width: Fill, height: Fill, flow: Overlay,
                    dem_cards = <PortalList> {
                        width: Fill, height: Fill,
                        scroll_bar: <ScrollBar> {}
                        DemosCardsRow = <DemosCardsRow> {}
                    }
                    nothing = <View> {
                        width: Fill, height: Fill, visible: false,
                        flow: Down, spacing: 12.0, align: { x: 0.5, y: 0.4 },
                        dem_nothing = <Label> { width: Fit, height: Fit, padding: 0.0, draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 10.5 } color: #x98a2ab } }
                        dem_retry = <DemosButton> { text: "Try again" }
                    }
                }

                detail = <ScrollYView> {
                    width: 330.0, height: Fill, flow: Down,
                    picture = <DemosPicture> { draw_bg: { square_bottom: 0.0 } image = { draw_bg: { square_bottom: 0.0 } } }
                    dem_name = <Label> { width: Fill, height: Fit, padding: 0.0, margin: { top: 7.0, bottom: 3.0 }, draw_text: { text_style: <THEME_FONT_BOLD> { font_size: 13.5 } color: #xffffff } }
                    dem_about = <DemosParagraph> {}
                    <DemosHeading> { text: "What it shows" }
                    <View> {
                        width: Fill, height: Fit, flow: RightWrap,
                        chip_0 = <DemosChip> {} chip_1 = <DemosChip> {} chip_2 = <DemosChip> {} chip_3 = <DemosChip> {}
                        chip_4 = <DemosChip> {} chip_5 = <DemosChip> {} chip_6 = <DemosChip> {} chip_7 = <DemosChip> {}
                    }
                    <DemosHeading> { text: "Runs on" }
                    dem_runs_on = <DemosParagraph> {}
                    <DemosHeading> { text: "Opens as" }
                    <DemosParagraph> { text: "A project of yours: change it as you like, the original stays in the gallery." }
                }
            }

            <View> { width: Fill, height: 1.0, margin: { left: 1.0, right: 1.0 }, show_bg: true, draw_bg: { color: #x333b3f } }
            <View> {
                width: Fill, height: Fit,
                flow: Right, spacing: 10.0, align: { y: 1.0 },
                padding: { left: 14.0, right: 14.0, top: 12.0, bottom: 12.0 },
                <View> {
                    width: Fill, height: Fit, flow: Down, spacing: 4.0,
                    <DemosLabel> { draw_text: { text_style: <THEME_FONT_REGULAR> { font_size: 9.0 } } text: "Folder" }
                    dem_folder = <DemosInput> {}
                }
                dem_browse = <DemosButton> { text: "…" }
                dem_source = <DemosButton> { text: "See the source" }
                dem_open = <DemosPrimaryButton> { text: "Open demo" }
                dem_cancel = <DemosButton> { text: "Cancel" }
            }
            <View> {
                width: Fill, height: Fit, padding: { left: 14.0, right: 14.0, bottom: 14.0 },
                dem_line = <Label> {
                    width: Fill, height: Fit, padding: 0.0,
                    draw_text: {
                        text_style: <THEME_FONT_REGULAR> { font_size: 9.4 } color: #x98a2ab
                        instance refused: 0.0
                        fn get_color(self) -> vec4 { return mix(self.color, #xf0a39c, self.refused); }
                    }
                }
            }
        }
    }
}

#[derive(Live, LiveHook, Widget)]
pub struct DemosView {
    #[deref]
    view: View,
    #[rust]
    groups: Vec<(String, usize, bool)>,
    #[rust]
    cards: Vec<(String, String, PathBuf, bool)>,
    /// The picture of the demo picked.
    #[rust]
    picture: Option<PathBuf>,
    /// The pictures asked for; none while one is on its way, and when it cannot be read.
    #[rust]
    pictures: HashMap<PathBuf, Option<Texture>>,
    /// The list the pictures are of: another one may bring others with the same names.
    #[rust]
    edition: usize,
}

impl Widget for DemosView {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if let Event::Actions(actions) = event {
            for read in actions
                .iter()
                .filter_map(|a| a.downcast_ref::<PictureRead>())
            {
                let image = read.image.borrow_mut().take();
                if let Some(image) = image.filter(|_| read.edition == self.edition) {
                    let texture = image.into_new_texture(cx);
                    self.pictures.insert(read.path.clone(), Some(texture));
                    self.redraw(cx);
                }
            }
        }
        self.view.handle_event(cx, event, scope);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        if let Some(path) = self.picture.clone() {
            let slot = self.view.view(id!(detail.picture));
            let aspect = self.show_picture(cx, &slot, &path);
            let height = (PICTURE.0 / aspect).min(PICTURE.1);
            slot.apply_over(cx, live! { height: (height) });
        }
        let groups = self.view.portal_list(id!(dem_groups));
        let cards = self.view.portal_list(id!(dem_cards));
        while let Some(step) = self.view.draw_walk(cx, scope, walk).step() {
            if let Some(mut list) = groups.borrow_mut_if_eq(&step) {
                self.draw_groups(cx, scope, &mut list);
            } else if let Some(mut list) = cards.borrow_mut_if_eq(&step) {
                self.draw_cards(cx, scope, &mut list);
            }
        }
        DrawStep::done()
    }
}

impl DemosView {
    fn draw_groups(&self, cx: &mut Cx2d, scope: &mut Scope, list: &mut PortalList) {
        list.set_item_range(cx, 0, self.groups.len());
        while let Some(at) = list.next_visible_item(cx) {
            let Some((name, count, shown)) = self.groups.get(at) else {
                continue;
            };
            let item = list.item(cx, at, live_id!(DemosGroupRow));
            let picked = f64::from(u8::from(*shown));
            let ink = live! { draw_text: { picked: (picked) } };
            item.view(id!(back))
                .apply_over(cx, live! { draw_bg: { picked: (picked) } });
            for (label, text) in [(id!(name), name), (id!(count), &count.to_string())] {
                item.label(label).set_text(cx, text);
                item.label(label).apply_over(cx, ink);
            }
            item.draw_all(cx, scope);
        }
    }

    fn draw_cards(&mut self, cx: &mut Cx2d, scope: &mut Scope, list: &mut PortalList) {
        let cards = std::mem::take(&mut self.cards);
        list.set_item_range(cx, 0, cards.len().div_ceil(2));
        while let Some(at) = list.next_visible_item(cx) {
            if at * 2 >= cards.len() {
                continue;
            }
            let item = list.item(cx, at, live_id!(DemosCardsRow));
            for (side, path) in SIDES.into_iter().enumerate() {
                let slot = item.view(path);
                let card = cards.get(at * 2 + side);
                slot.set_visible(cx, card.is_some());
                let Some((name, line, picture, picked)) = card else {
                    continue;
                };
                let picked = f64::from(u8::from(*picked));
                slot.view(id!(back))
                    .apply_over(cx, live! { draw_bg: { picked: (picked) } });
                slot.label(id!(name)).set_text(cx, name);
                slot.label(id!(line)).set_text(cx, line);
                self.show_picture(cx, &slot.view(id!(picture)), picture);
            }
            item.draw_all(cx, scope);
        }
        self.cards = cards;
    }

    /// Shows the picture at `path` in `slot`, read in the background; its width over its
    /// height, as far as it is known. One that is not there, or is broken, leaves the box.
    fn show_picture(&mut self, cx: &mut Cx, slot: &ViewRef, path: &Path) -> f64 {
        if !self.pictures.contains_key(path) {
            self.pictures.insert(path.to_path_buf(), None);
            let (path, edition) = (path.to_path_buf(), self.edition);
            std::thread::spawn(move || {
                let image = RefCell::new(read_picture(&path));
                Cx::post_action(PictureRead {
                    path,
                    edition,
                    image,
                });
            });
        }
        let texture = self.pictures.get(path).cloned().flatten();
        let size = texture
            .as_ref()
            .and_then(|t| t.get_format(cx).vec_width_height());
        let image = slot.image(id!(image));
        // Drawn with no texture it would show whatever the graphics card has at hand
        image.set_visible(cx, size.is_some());
        image.set_texture(cx, texture);
        let (width, height) = size.unwrap_or((16, 10));
        let aspect = width.max(1) as f64 / height.max(1) as f64;
        image.apply_over(cx, live! { draw_bg: { picture_aspect: (aspect) } });
        aspect
    }

    /// Shows what the screen is now.
    pub fn set_view(
        &mut self,
        cx: &mut Cx,
        search: &str,
        folder: &str,
        retry: bool,
        edition: usize,
        p: DemosParts,
    ) {
        let (groups, cards, detail, nothing, line, refused, main) = p;
        (self.groups, self.cards) = (groups, cards);
        if self.edition != edition {
            self.edition = edition;
            self.pictures.clear();
        }
        for (id, text) in [(id!(dem_search), search), (id!(dem_folder), folder)] {
            let input = self.view.text_input(id);
            if input.text() != text {
                input.set_text(cx, text);
            }
            if text.is_empty() {
                // The change to the grey of its hint ran while the screen was hidden, and
                // nobody drew it
                input.apply_over(cx, live! { draw_text: { empty: 1.0 } });
            }
        }
        self.view
            .view(id!(detail))
            .set_visible(cx, detail.is_some());
        for id in [id!(dem_browse), id!(dem_source), id!(dem_open)] {
            let button = self.view.button(id);
            button.set_enabled(cx, detail.is_some());
            // Said again it would start the change of colour over, and draw with no end
            if button.disabled(cx) != detail.is_none() {
                button.set_disabled(cx, detail.is_none());
            }
        }
        self.picture = None;
        if let Some((name, about, shows, runs_on, picture)) = detail {
            self.view.label(id!(dem_name)).set_text(cx, &name);
            self.view.label(id!(dem_about)).set_text(cx, &about);
            self.view.label(id!(dem_runs_on)).set_text(cx, &runs_on);
            for (at, id) in CHIPS.into_iter().enumerate() {
                let chip = self.view.view(id);
                chip.set_visible(cx, at < shows.len());
                let text = shows.get(at).map_or("", String::as_str);
                chip.label(id!(label)).set_text(cx, text);
            }
            self.picture = Some(picture);
        }
        self.view
            .view(id!(nothing))
            .set_visible(cx, nothing.is_some());
        let says = nothing.unwrap_or_default();
        self.view.label(id!(dem_nothing)).set_text(cx, &says);
        self.view.button(id!(dem_retry)).set_visible(cx, retry);
        self.view.button(id!(dem_open)).set_text(cx, main);
        let last = self.view.label(id!(dem_line));
        last.set_text(cx, &line);
        let refused = f64::from(u8::from(refused));
        last.apply_over(cx, live! { draw_text: { refused: (refused) } });
        self.redraw(cx);
    }

    fn action(&self, actions: &Actions) -> DemosAction {
        let pressed = |id| self.view.button(id).clicked(actions);
        let search = self.view.text_input(id!(dem_search));
        let folder = self.view.text_input(id!(dem_folder));
        for (id, action) in [
            (id!(dem_close), DemosAction::Close),
            (id!(dem_cancel), DemosAction::Close),
            (id!(dem_browse), DemosAction::Browse),
            (id!(dem_source), DemosAction::Source),
            (id!(dem_open), DemosAction::Open),
            (id!(dem_retry), DemosAction::Retry),
        ] {
            if pressed(id) {
                return action;
            }
        }
        if search.escaped(actions) || folder.escaped(actions) {
            return DemosAction::Close;
        }
        if let Some(text) = search.changed(actions) {
            return DemosAction::Search(text);
        }
        if let Some(text) = folder.changed(actions) {
            return DemosAction::Folder(text);
        }
        if folder.returned(actions).is_some() {
            return DemosAction::Open;
        }
        let groups = self.view.portal_list(id!(dem_groups));
        for (at, item) in groups.items_with_actions(actions) {
            if item.button(id!(hit)).clicked(actions) {
                return DemosAction::Group(at);
            }
        }
        let cards = self.view.portal_list(id!(dem_cards));
        for (at, item) in cards.items_with_actions(actions) {
            for (side, path) in SIDES.into_iter().enumerate() {
                if item.view(path).button(id!(hit)).clicked(actions) {
                    return DemosAction::Pick(at * 2 + side);
                }
            }
        }
        DemosAction::None
    }
}

impl DemosViewRef {
    /// See [`DemosView::set_view`].
    pub fn set_view(
        &self,
        cx: &mut Cx,
        search: &str,
        folder: &str,
        retry: bool,
        edition: usize,
        p: DemosParts,
    ) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.set_view(cx, search, folder, retry, edition, p);
        }
    }

    /// Reads what the person did this frame, if anything.
    pub fn action(&self, actions: &Actions) -> DemosAction {
        self.borrow()
            .map_or(DemosAction::None, |inner| inner.action(actions))
    }
}
