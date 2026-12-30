//! What the screen shows and what its gestures do.

use std::time::Duration;

use super::chain::{Hash, REWARD};
use super::lab::{Lab, WORK};
use crate::form_main_designer::{Canvas, Color, FormMain, Strings, TextAlign};

const TEXT: Color = rgb(0x1B, 0x24, 0x33);
const DIM: Color = rgb(0x66, 0x70, 0x85);
const LINE: Color = rgb(0xDC, 0xE2, 0xEC);
const WHITE: Color = rgb(0xFF, 0xFF, 0xFF);
const BLUE: Color = rgb(0x2F, 0x5B, 0xEA);
const SOFT: Color = rgb(0xEE, 0xF3, 0xFF);
const RED: Color = rgb(0xB4, 0x23, 0x18);
const PINK: Color = rgb(0xFD, 0xEE, 0xEC);
const GREEN: Color = rgb(0x12, 0x80, 0x5C);

/// A block on the chain, and the room of the link to the next one.
const CARD: f32 = 184.0;
const LINK: f32 = 27.0;
/// How long each turn of the timer searches, so that the screen never waits.
const TURN: Duration = Duration::from_millis(12);

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b, a: 255 }
}

fn coins(amount: u64) -> String {
    match amount {
        1 => "1 coin".into(),
        _ => format!("{amount} coins"),
    }
}

impl FormMain {
    pub(super) fn start(&mut self) {
        match Lab::open(WORK) {
            Ok(lab) => self.data.lab = lab,
            Err(why) => self.lbl_refusal.text = format!("No wallet could be made: {why}"),
        }
        let mut names = Strings::new();
        for person in &self.data.lab.people {
            names.push(person.name);
        }
        for (combo, at) in [
            (&mut self.cbo_from, 0),
            (&mut self.cbo_to, 1),
            (&mut self.cbo_miner, 0),
        ] {
            combo.items = names.clone();
            combo.selected = Some(at);
            combo.text = self.data.lab.people.get(at).map_or("", |p| p.name).into();
        }
        self.lbl_work.text =
            "The chain is empty. Mine the first block: that is where coins come from.".into();
        self.show();
    }

    pub(super) fn sign_and_send(&mut self) {
        let (Some(from), Some(to)) = (self.cbo_from.selected, self.cbo_to.selected) else {
            return;
        };
        let amount = u64::try_from(self.spn_amount.value).unwrap_or(0);
        let sent = self.data.lab.send(from, to, amount);
        self.lbl_refusal.text = sent.err().unwrap_or_default();
        self.show();
    }

    pub(super) fn start_mining(&mut self) {
        if let Some(miner) = self.cbo_miner.selected {
            self.data.lab.mine(miner);
        }
        self.show();
    }

    pub(super) fn redo_work(&mut self) {
        self.data.lab.mine_again();
        self.show();
    }

    pub(super) fn search_more(&mut self) {
        let found = self.data.lab.search(TURN);
        self.lbl_work.text = match found {
            None => format!(
                "Trying numbers until the fingerprint begins with {WORK} zero bits: {} so far.",
                self.data.lab.tried()
            ),
            Some(Ok(tried)) => format!("Found, after {tried} numbers."),
            Some(Err(why)) => format!("The block was refused: {why}."),
        };
        self.show();
    }

    pub(super) fn move_choice(&mut self, by: isize) {
        let lab = &mut self.data.lab;
        let last = lab.ledger.blocks.len().saturating_sub(1);
        lab.chosen = lab.chosen.saturating_add_signed(by).min(last);
        self.show();
    }

    pub(super) fn choose_at(&mut self, x: f32) {
        let card = (x / (CARD + LINK)) as usize;
        let place = self.first_shown(self.pbx_chain.width) + card;
        if place < self.data.lab.ledger.blocks.len() {
            self.data.lab.chosen = place;
            self.show();
        }
    }

    pub(super) fn change_amount(&mut self) {
        self.data.lab.cheat();
        self.show();
    }

    pub(super) fn ask_the_others(&mut self) {
        self.data.lab.ask_others();
        self.show();
    }

    /// Everything that depends on the state of the chain.
    fn show(&mut self) {
        let lab = &self.data.lab;
        let (some, mining, changed) = (
            !lab.ledger.blocks.is_empty(),
            lab.is_mining(),
            lab.is_changed(),
        );
        let (state, color) = match lab.fault {
            Some(fault) => (format!("Not valid: {fault}."), RED),
            None if some => (
                "Valid: every block was checked from the first.".into(),
                GREEN,
            ),
            None => (String::new(), GREEN),
        };
        self.lbl_state.text = state;
        self.lbl_state.font.color = color.into();
        self.lbl_block.text = match some {
            true => format!("Block {}", lab.chosen),
            false => "Block".into(),
        };
        self.btn_before.enabled = lab.chosen > 0;
        self.btn_after.enabled = lab.chosen + 1 < lab.ledger.blocks.len();
        self.btn_send.enabled = !mining && !changed;
        self.btn_mine.enabled = !mining && !changed;
        self.btn_change.enabled = some && !mining;
        self.btn_again.enabled = changed && !mining;
        self.btn_ask.enabled = changed && !mining;
        self.tmr_work.enabled = mining;
    }

    /// The first block on the screen, so that the chosen one is always in sight.
    fn first_shown(&self, width: f32) -> usize {
        let fit = (((width + LINK) / (CARD + LINK)) as usize).max(1);
        let lab = &self.data.lab;
        let last = lab.ledger.blocks.len().saturating_sub(fit);
        lab.chosen.saturating_sub(fit / 2).min(last)
    }

    /// The blocks as cards, each tied to the one before.
    pub(super) fn draw_chain(&self, canvas: &mut Canvas) {
        let lab = &self.data.lab;
        let (width, height) = (canvas.width(), canvas.height());
        if lab.ledger.blocks.is_empty() {
            canvas.set_text_align(TextAlign::Center);
            canvas.set_font_size(12.0);
            canvas.set_fill_style(DIM);
            canvas.fill_text("There are no blocks yet.", width / 2.0, height / 2.0 - 10.0);
            return;
        }
        let first = self.first_shown(width);
        for (place, block) in lab.ledger.blocks.iter().enumerate().skip(first) {
            let x = (place - first) as f32 * (CARD + LINK);
            if x + CARD > width + 1.0 {
                break;
            }
            let doubtful = lab.is_doubtful(place);
            let (strong, soft) = if doubtful { (RED, PINK) } else { (BLUE, SOFT) };
            if place > first {
                canvas.set_fill_style(if doubtful { RED } else { LINE });
                canvas.fill_round_rect(x - LINK, height / 2.0 - 2.0, LINK, 4.0, 2.0);
            }
            canvas.set_fill_style(WHITE);
            canvas.fill_round_rect(x, 0.0, CARD, height, 8.0);
            canvas.set_fill_style(soft);
            canvas.fill_round_rect(x + 1.0, 1.0, CARD - 2.0, 38.0, 7.0);
            let chosen = place == lab.chosen;
            canvas.set_line_width(if chosen { 2.0 } else { 1.0 });
            canvas.set_stroke_style(if chosen || doubtful { strong } else { LINE });
            canvas.stroke_round_rect(x + 1.0, 1.0, CARD - 2.0, height - 2.0, 8.0);

            canvas.set_text_align(TextAlign::Left);
            canvas.set_font_size(11.0);
            canvas.set_font_bold(true);
            canvas.set_fill_style(strong);
            canvas.fill_text(&format!("Block {place}"), x + 14.0, 11.0);
            canvas.set_font_bold(false);
            let mut line = |title: &str, value: &str, y: f32| {
                canvas.set_font_size(8.5);
                canvas.set_font_mono(false);
                canvas.set_fill_style(DIM);
                canvas.fill_text(title, x + 14.0, y);
                canvas.set_font_size(10.0);
                canvas.set_font_mono(true);
                canvas.set_fill_style(TEXT);
                canvas.fill_text(value, x + 14.0, y + 14.0);
            };
            let previous = match place {
                0 => "nothing before".to_string(),
                _ => block.previous.short(),
            };
            line("PREVIOUS", &previous, 48.0);
            line("FINGERPRINT", &block.hash().short(), 86.0);
            line("PROOF", &block.proof.to_string(), 124.0);
            canvas.set_font_mono(false);
            canvas.set_font_size(9.0);
            canvas.set_fill_style(DIM);
            let count = match block.transfers.len() {
                0 | 1 => "only the reward".to_string(),
                2 => "1 transfer".to_string(),
                more => format!("{} transfers", more - 1),
            };
            canvas.fill_text(&count, x + 14.0, height - 24.0);
        }
    }

    pub(super) fn draw_people(&self, canvas: &mut Canvas) {
        let lab = &self.data.lab;
        for (at, person) in lab.people.iter().enumerate() {
            let (y, who) = (at as f32 * 42.0, person.wallet.address());
            canvas.set_fill_style(SOFT);
            canvas.fill_circle(16.0, y + 18.0, 15.0);
            canvas.set_text_align(TextAlign::Center);
            canvas.set_font_size(11.0);
            canvas.set_font_bold(true);
            canvas.set_fill_style(BLUE);
            canvas.fill_text(&person.name[..1], 16.0, y + 10.0);
            canvas.set_text_align(TextAlign::Left);
            canvas.set_font_size(10.0);
            canvas.set_fill_style(TEXT);
            canvas.fill_text(person.name, 42.0, y + 3.0);
            canvas.set_text_align(TextAlign::Right);
            canvas.fill_text(&coins(lab.ledger.balance(who)), canvas.width(), y + 10.0);
            canvas.set_font_bold(false);
            canvas.set_text_align(TextAlign::Left);
            canvas.set_font_size(8.5);
            canvas.set_font_mono(true);
            canvas.set_fill_style(DIM);
            canvas.fill_text(&who.short(), 42.0, y + 20.0);
            canvas.set_font_mono(false);
        }
    }

    pub(super) fn draw_waiting(&self, canvas: &mut Canvas) {
        let lab = &self.data.lab;
        let miner = self.cbo_miner.text.as_str();
        canvas.set_font_size(10.0);
        canvas.set_fill_style(GREEN);
        canvas.fill_text(&format!("{REWARD} new coins for {miner}"), 0.0, 2.0);
        if lab.ledger.waiting.is_empty() {
            canvas.set_fill_style(DIM);
            canvas.fill_text("No transfer waits for it.", 0.0, 28.0);
        }
        let room = ((canvas.height() - 28.0) / 24.0) as usize;
        let hidden = lab.ledger.waiting.len().saturating_sub(room);
        let shown = room - usize::from(hidden > 0);
        for (at, transfer) in lab.ledger.waiting.iter().take(shown).enumerate() {
            canvas.set_fill_style(TEXT);
            canvas.fill_text(&lab.tell(transfer), 0.0, 28.0 + at as f32 * 24.0);
        }
        if hidden > 0 {
            canvas.set_fill_style(DIM);
            let more = format!("and {} more", hidden + 1);
            canvas.fill_text(&more, 0.0, 28.0 + shown as f32 * 24.0);
        }
    }

    pub(super) fn draw_block(&self, canvas: &mut Canvas) {
        let lab = &self.data.lab;
        let Some(block) = lab.ledger.blocks.get(lab.chosen) else {
            canvas.set_font_size(10.0);
            canvas.set_fill_style(DIM);
            canvas.fill_text("What is in a block appears here.", 0.0, 2.0);
            return;
        };
        let mut y = 2.0;
        for (title, hash, enough) in [
            ("Fingerprint of the block before", block.previous, true),
            (
                "Its own fingerprint",
                block.hash(),
                block.hash().leading_zeros() >= WORK,
            ),
        ] {
            canvas.set_font_size(9.0);
            canvas.set_fill_style(DIM);
            canvas.fill_text(title, 0.0, y);
            canvas.set_font_mono(true);
            canvas.set_fill_style(if enough { TEXT } else { RED });
            for (half, letters) in halves(hash).iter().enumerate() {
                canvas.fill_text(letters, 0.0, y + 17.0 + half as f32 * 15.0);
            }
            canvas.set_font_mono(false);
            y += 58.0;
        }
        canvas.set_font_size(9.0);
        canvas.set_fill_style(DIM);
        canvas.fill_text("What it says", 0.0, y);
        canvas.set_font_size(10.0);
        let room = ((canvas.height() - y - 20.0) / 22.0) as usize;
        for (at, transfer) in block.transfers.iter().rev().take(room).enumerate() {
            let sound = transfer.from.is_none() || transfer.is_signed();
            canvas.set_fill_style(if sound { TEXT } else { RED });
            canvas.fill_text(&lab.tell(transfer), 0.0, y + 20.0 + at as f32 * 22.0);
        }
    }
}

/// The 64 letters of a fingerprint, in two lines.
fn halves(hash: Hash) -> [String; 2] {
    let mut first = hash.to_string();
    let second = first.split_off(32);
    [first, second]
}
