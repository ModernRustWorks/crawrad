use crate::form_main_designer::*;

pub mod compute;
mod lab;
mod view;

/// Your own data for this form: add the fields your handlers share, and
/// read them as `self.data.<field>`. CrawRAD never touches this struct.
#[derive(Default)]
pub struct FormMainData {
    lab: lab::Lab,
}

impl FormMain {
    /// `form_main.on_create`
    pub fn open(&mut self) {
        self.start();
    }

    /// `form_main.on_resize`
    pub fn fit(&mut self) {
        self.fit_picture();
    }

    /// `img_figure.on_mouse_down`
    pub fn press(&mut self, e: MouseEvent) {
        self.zoom_at(e);
    }

    /// `rdb_processor.on_click` and `rdb_card.on_click`
    pub fn choose(&mut self) {
        self.choose_who();
    }

    /// `cbo_turns.on_change`
    pub fn change_turns(&mut self) {
        self.set_turns();
    }

    /// `btn_dive.on_click`
    pub fn dive(&mut self) {
        self.start_or_stop();
    }

    /// `tmr_dive.on_timer`
    pub fn deeper(&mut self) {
        self.one_step();
    }

    /// `btn_whole.on_click`
    pub fn whole(&mut self) {
        self.show_whole();
    }

    /// `pbx_times.on_paint`
    pub fn paint_times(&mut self, canvas: &mut Canvas) {
        self.draw_times(canvas);
    }
}
