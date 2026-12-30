//! What the screen shows and what its gestures do.

use std::time::Duration;

use super::compute::Card;
use super::lab::Who;
use crate::form_main_designer::{Canvas, Color, FormMain, MouseButton, MouseEvent, TextAlign};

const TEXT: Color = rgb(0x1B, 0x24, 0x33);
const DIM: Color = rgb(0x66, 0x70, 0x85);
const TRACK: Color = rgb(0xED, 0xF0, 0xF5);
const ORANGE: Color = rgb(0xD9, 0x6B, 0x2B);
const GREEN: Color = rgb(0x2E, 0x9E, 0x5B);
/// The turns a point is given when the program starts: the second choice of the list.
const TURNS: u32 = 2000;

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b, a: 255 }
}

fn milliseconds(time: Option<Duration>) -> String {
    time.map_or_else(
        || "not yet".into(),
        |time| format!("{:.1} ms", time.as_secs_f64() * 1000.0),
    )
}

impl FormMain {
    pub(super) fn start(&mut self) {
        match Card::open() {
            Ok(Some(card)) => {
                let how = if card.from_source {
                    "running kernel.cu, translated now"
                } else {
                    "running kernel.ptx: no CUDA Toolkit here"
                };
                self.lbl_card.text = format!("{}\n{how}", card.name);
                self.data.lab.card = Some(card);
                self.data.lab.who = Who::Card;
            }
            Ok(None) => {
                self.lbl_card.text =
                    "There is no NVIDIA card here: the processor does all of it.".into();
            }
            Err(why) => self.lbl_error.text = why,
        }
        if cfg!(debug_assertions) {
            self.lbl_build.text = "This is a Debug build, where Rust is slower. \
                                   Run it in Release for a fair comparison."
                .into();
        }
        let has_card = self.data.lab.card.is_some();
        self.rdb_card.enabled = has_card;
        self.rdb_card.checked = has_card;
        self.rdb_processor.checked = !has_card;
        self.show_whole();
    }

    pub(super) fn show_whole(&mut self) {
        let (width, height) = self.size();
        self.data.lab.whole(width, height, self.turns());
        self.compare();
    }

    /// The picture has one point for each point of its place on the screen.
    fn size(&self) -> (u32, u32) {
        (self.img_figure.width as u32, self.img_figure.height as u32)
    }

    fn turns(&self) -> u32 {
        self.cbo_turns.text.parse().unwrap_or(TURNS)
    }

    pub(super) fn fit_picture(&mut self) {
        let (width, height) = self.size();
        let lab = &mut self.data.lab;
        if let Some(view) = lab.view
            && (view.width, view.height) != (width, height)
        {
            lab.view = Some(view.sized(width, height));
            self.compare();
        }
    }

    pub(super) fn set_turns(&mut self) {
        let limit = self.turns();
        let lab = &mut self.data.lab;
        lab.view = lab.view.map(|view| super::compute::View { limit, ..view });
        self.compare();
    }

    /// The left button goes closer to the point, and the right one away from it.
    pub(super) fn zoom_at(&mut self, e: MouseEvent) {
        let times = if e.button == MouseButton::Left {
            2.0
        } else {
            0.5
        };
        self.data.lab.go(e.x, e.y, times);
        self.compare();
    }

    pub(super) fn choose_who(&mut self) {
        self.data.lab.who = if self.rdb_card.checked {
            Who::Card
        } else {
            Who::Processor
        };
    }

    pub(super) fn start_or_stop(&mut self) {
        let diving = !self.tmr_dive.enabled;
        self.tmr_dive.enabled = diving;
        self.btn_dive.text = if diving { "Stop" } else { "Dive in" }.into();
        if !diving {
            self.compare();
        }
    }

    pub(super) fn one_step(&mut self) {
        self.data.lab.dive();
        let picture = self.data.lab.draw();
        self.show(picture);
    }

    /// At rest the two count the same picture.
    fn compare(&mut self) {
        let picture = self.data.lab.compare();
        self.show(picture);
    }

    fn show(&mut self, picture: Result<Vec<u32>, String>) {
        let lab = &self.data.lab;
        match (picture, lab.view) {
            (Ok(points), Some(view)) => {
                self.img_figure
                    .picture
                    .set_pixels(view.width, view.height, points);
            }
            (Err(why), _) => self.lbl_error.text = why,
            _ => {}
        }
        self.lbl_result.text = match (lab.times_faster(), lab.same) {
            (Some(times), Some(true)) => {
                format!("The card was {times:.0} times faster, and every point is the same.")
            }
            (Some(times), Some(false)) => {
                format!("The card was {times:.0} times faster, but some points are not the same.")
            }
            (Some(_), None) => "Stop the dive to compare the two on the same picture.".into(),
            (None, _) => String::new(),
        };
    }

    /// A bar for each one, the longest for the one that took more.
    pub(super) fn draw_times(&self, canvas: &mut Canvas) {
        let lab = &self.data.lab;
        let width = canvas.width();
        let rows = [
            ("Processor", lab.processor_took, ORANGE),
            ("Graphics card", lab.card_took, GREEN),
        ];
        let most = rows.iter().filter_map(|row| row.1).max();
        canvas.set_font_size(10.0);
        for (at, (name, took, color)) in rows.into_iter().enumerate() {
            let y = at as f32 * 50.0;
            canvas.set_text_align(TextAlign::Left);
            canvas.set_fill_style(TEXT);
            canvas.fill_text(name, 0.0, y);
            canvas.set_text_align(TextAlign::Right);
            canvas.set_fill_style(DIM);
            canvas.fill_text(&milliseconds(took), width, y);
            canvas.set_fill_style(TRACK);
            canvas.fill_round_rect(0.0, y + 21.0, width, 10.0, 5.0);
            if let (Some(took), Some(most)) = (took, most) {
                let part = took.as_secs_f32() / most.as_secs_f32().max(1.0e-9);
                canvas.set_fill_style(color);
                canvas.fill_round_rect(0.0, y + 21.0, (width * part).max(4.0), 10.0, 5.0);
            }
        }
    }
}
