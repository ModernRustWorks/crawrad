use crate::form_main_designer::*;

pub mod chain;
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

    /// `btn_send.on_click`
    pub fn send(&mut self) {
        self.sign_and_send();
    }

    /// `btn_mine.on_click`
    pub fn mine(&mut self) {
        self.start_mining();
    }

    /// `tmr_work.on_timer`
    pub fn work(&mut self) {
        self.search_more();
    }

    /// `btn_before.on_click`
    pub fn block_before(&mut self) {
        self.move_choice(-1);
    }

    /// `btn_after.on_click`
    pub fn block_after(&mut self) {
        self.move_choice(1);
    }

    /// `pbx_chain.on_mouse_down`
    pub fn choose_block(&mut self, e: MouseEvent) {
        self.choose_at(e.x);
    }

    /// `btn_change.on_click`
    pub fn cheat(&mut self) {
        self.change_amount();
    }

    /// `btn_again.on_click`
    pub fn mine_again(&mut self) {
        self.redo_work();
    }

    /// `btn_ask.on_click`
    pub fn ask(&mut self) {
        self.ask_the_others();
    }

    /// `pbx_chain.on_paint`
    pub fn paint_chain(&mut self, canvas: &mut Canvas) {
        self.draw_chain(canvas);
    }

    /// `pbx_people.on_paint`
    pub fn paint_people(&mut self, canvas: &mut Canvas) {
        self.draw_people(canvas);
    }

    /// `pbx_waiting.on_paint`
    pub fn paint_waiting(&mut self, canvas: &mut Canvas) {
        self.draw_waiting(canvas);
    }

    /// `pbx_block.on_paint`
    pub fn paint_block(&mut self, canvas: &mut Canvas) {
        self.draw_block(canvas);
    }
}
