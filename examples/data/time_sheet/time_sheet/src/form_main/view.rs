//! What the main screen shows and what its gestures do.

use std::time::{SystemTime, UNIX_EPOCH};

use crawrad_binding::DatasetState;
use crawrad_runtime::clock::{time_of_day, today};

use super::sheet::{self, Week};
use super::store::{self, Running};
use crate::form_main_designer::{
    Canvas, Color, ComboBox, FormMain, ModalResult, Strings, TextAlign,
};
use crate::form_projects_designer::FormProjects;

const TEXT: Color = rgb(0x1E, 0x2A, 0x33);
const DIM: Color = rgb(0x64, 0x74, 0x8B);
const LINE: Color = rgb(0xDD, 0xE3, 0xEA);
const TEAL: Color = rgb(0x0F, 0x76, 0x6E);
const RED: Color = rgb(0xB4, 0x23, 0x18);
const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const ALL: &str = "All projects";

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b, a: 255 }
}

fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_secs())
}

/// A number the database added up.
fn minutes(text: &str) -> i64 {
    text.parse().unwrap_or(0)
}

impl FormMain {
    /// Opens the sheet on the week of today, with the clock as it was left.
    pub(super) fn start(&mut self) {
        let url = store::url();
        match store::prepare(&url).and_then(|()| store::running(&url)) {
            Ok(running) => self.data.running = running,
            Err(why) => self.lbl_error.text = format!("The sheet cannot be opened: {why}"),
        }
        self.conn1.url = url;
        if let Some(clock) = &self.data.running {
            self.edt_doing.text.clone_from(&clock.note);
        }
        self.show_only();
        self.go_to_today();
        self.show_clock_state();
    }

    /// The projects may have changed on the other screen.
    pub(super) fn read_again(&mut self) {
        self.ds_projects.refresh();
        self.ds_entries.refresh();
        self.ds_days.refresh();
    }

    pub(super) fn go_to_today(&mut self) {
        self.go_to(Week::of(&today()).unwrap_or_default());
    }

    pub(super) fn go_to(&mut self, week: Week) {
        self.data.week = week;
        self.lbl_week.text = week.title();
        let (start, end) = (week.day(0), week.day(7));
        for dataset in [&mut self.ds_entries.dataset, &mut self.ds_days.dataset] {
            dataset.set_param("start", start.as_str());
            dataset.set_param("end", end.as_str());
        }
    }

    /// The project the week is shown for; empty is all of them.
    fn only(&self) -> &str {
        match self.cbo_filter.text.as_str() {
            ALL => "",
            name => name,
        }
    }

    pub(super) fn show_only(&mut self) {
        let only = self.only().to_string();
        self.ds_entries.set_param("project", only.as_str());
        self.ds_days.set_param("project", only.as_str());
    }

    // ---- the clock ----

    pub(super) fn turn_clock(&mut self) {
        if self.data.running.is_some() {
            self.stop_clock();
        } else {
            self.start_clock();
        }
    }

    fn start_clock(&mut self) {
        let project = self.cbo_doing.text.trim().to_string();
        if project.is_empty() {
            self.toast1.show("Choose a project first.");
            return;
        }
        let clock = Running {
            since: now(),
            day: today(),
            started: time_of_day().chars().take(5).collect(),
            project,
            note: self.edt_doing.text.trim().to_string(),
        };
        if let Err(why) = store::keep_running(&self.conn1.url, Some(&clock)) {
            self.toast1.show(format!("The clock cannot start: {why}"));
            return;
        }
        self.data.running = Some(clock);
        self.show_clock_state();
    }

    /// Saves the time worked: `start_entry` fills the record.
    fn stop_clock(&mut self) {
        self.data.stopping = true;
        self.ds_entries.insert();
        self.ds_entries.post();
    }

    pub(super) fn show_clock(&mut self) {
        let since = self.data.running.as_ref().map(|clock| clock.since);
        let worked = since.map_or(0, |since| now().saturating_sub(since));
        self.lbl_clock.text = sheet::clock(worked);
    }

    /// The button, the menu and the boxes say whether the clock runs.
    fn show_clock_state(&mut self) {
        let runs = self.data.running.is_some();
        let (button, menu, colour) = if runs {
            ("Stop", "Stop the clock", RED)
        } else {
            ("Start", "Start the clock", TEAL)
        };
        self.btn_clock.text = button.to_string();
        self.btn_clock.color = colour;
        self.act_clock.text = menu.to_string();
        self.lbl_clock.font.color = if runs { TEAL } else { DIM }.into();
        self.edt_doing.enabled = !runs;
        self.cbo_doing.enabled = !runs;
        self.tmr_clock.enabled = runs;
        self.show_clock();
    }

    // ---- the entries ----

    /// What a new entry starts with: the time of the clock, or an empty one.
    pub(super) fn start_entry(&mut self) {
        let clock = self.data.running.clone().filter(|_| self.data.stopping);
        let only = self.only().to_string();
        let entry = &mut self.ds_entries;
        let filled = if let Some(clock) = clock {
            let worked = sheet::minutes_worked(now().saturating_sub(clock.since));
            vec![
                entry.day.set_text(&clock.day),
                entry.started.set_text(&clock.started),
                entry.project.set_text(&clock.project),
                entry.note.set_text(&clock.note),
                entry.minutes.set_text(&worked.to_string()),
            ]
        } else {
            let day = self.data.week.day_for_new(&today());
            vec![
                entry.day.set_text(&day),
                entry.project.set_text(if only.is_empty() { &self.cbo_doing.text } else { &only }),
            ]
        };
        let refused = filled.into_iter().find_map(Result::err);
        self.lbl_error.text = refused.unwrap_or_default();
    }

    /// Shows the week of the entry just saved, and lets the clock go.
    pub(super) fn follow_saved(&mut self) {
        self.lbl_error.text.clear();
        if std::mem::take(&mut self.data.stopping) {
            if let Err(why) = store::keep_running(&self.conn1.url, None) {
                self.lbl_error.text = why;
            }
            self.data.running = None;
            self.edt_doing.text.clear();
            self.show_clock_state();
            let (time, project) = (self.worked(), self.ds_entries.project.text());
            self.toast1.show(format!("{time} on {project}, saved."));
        }
        if let Some(week) = Week::of(&self.ds_entries.day.text())
            && week != self.data.week
        {
            self.go_to(week);
        }
        if !self.only().is_empty() && self.only() != self.ds_entries.project.text() {
            self.cbo_filter.text = ALL.to_string();
            self.show_only();
        }
        self.ds_days.refresh();
    }

    /// Says beside the boxes what is refused, while it is typed. Only an entry that is
    /// saved can be deleted.
    pub(super) fn show_refusal(&mut self) {
        self.lbl_error.text = self.refused().unwrap_or_default();
        let entry = &self.ds_entries;
        self.btn_delete.enabled = entry.state() != DatasetState::Insert && !entry.rows().is_empty();
    }

    fn refused(&self) -> Option<String> {
        let entry = &self.ds_entries;
        entry.started.error().or_else(|| entry.minutes.error())
    }

    /// A refusal of the database, in the words of the person.
    pub(super) fn tell(&mut self, message: &str) {
        let missing = [
            (self.ds_entries.project.text(), "a project"),
            (self.ds_entries.minutes.text(), "the time worked"),
        ];
        let missing = missing.iter().find(|(text, _)| text.trim().is_empty());
        self.lbl_error.text = match (self.refused(), missing) {
            (Some(why), _) => why,
            (None, Some((_, what))) => format!("The entry needs {what}."),
            (None, None) => message.to_string(),
        };
        // the clock goes on: its time is not lost
        if std::mem::take(&mut self.data.stopping) {
            self.ds_entries.cancel();
        }
    }

    /// The time of the entry shown, as the person reads it.
    fn worked(&self) -> String {
        let mut text = self.ds_entries.minutes.text();
        Self::time_shown(&mut text);
        text
    }

    pub(super) fn time_shown(text: &mut String) {
        if let Ok(minutes) = text.parse() {
            *text = sheet::time(minutes);
        }
    }

    /// The minutes in what was typed; what is no time goes on as a number `time_checked`
    /// refuses.
    pub(super) fn time_read(text: &mut String) {
        if !text.is_empty() {
            *text = sheet::minutes_typed(text).unwrap_or(-1).to_string();
        }
    }

    pub(super) fn time_checked(text: &str, error: &mut String) {
        if text.starts_with('-') {
            *error = "The time is hours and minutes, up to 24:00, such as 1:30.".to_string();
        }
    }

    pub(super) fn start_read(text: &mut String) {
        if let Some(hour) = sheet::hour_typed(text) {
            *text = hour;
        }
    }

    pub(super) fn start_checked(text: &str, error: &mut String) {
        if !text.is_empty() && sheet::hour_typed(text).is_none() {
            *error = "The start is a time, such as 9:30.".to_string();
        }
    }

    pub(super) fn ask(&mut self) {
        if self.ds_entries.rows().is_empty() {
            return;
        }
        let entry = &self.ds_entries;
        self.dlg_delete.text = format!("Delete {} on {}?", self.worked(), entry.project.text());
        self.dlg_delete.execute();
    }

    pub(super) fn answered(&mut self) {
        if self.dlg_delete.modal_result == ModalResult::Yes {
            self.ds_entries.delete();
        }
    }

    // ---- the projects ----

    pub(super) fn show_projects(&mut self) {
        FormProjects::default().push();
    }

    pub(super) fn offer_projects(&mut self) {
        let names: Vec<String> = self.ds_projects.rows().iter().map(|row| row["name"].clone()).collect();
        offer(&mut self.cbo_doing, &names);
        offer(&mut self.cbo_project, &names);
        let mut all = vec![ALL.to_string()];
        all.extend(names.iter().cloned());
        offer(&mut self.cbo_filter, &all);
        if !all.contains(&self.cbo_filter.text) {
            self.cbo_filter.text = ALL.to_string();
            self.show_only();
        }
        if let Some(clock) = &self.data.running {
            self.cbo_doing.text.clone_from(&clock.project);
        } else if !names.contains(&self.cbo_doing.text) {
            self.cbo_doing.text = names.first().cloned().unwrap_or_default();
        }
        self.show_total();
    }

    /// The time of the week, beside what was planned for it.
    pub(super) fn show_total(&mut self) {
        let worked: i64 = self.ds_days.rows().iter().map(|row| minutes(&row["total"])).sum();
        let only = self.only().to_string();
        let projects = self.ds_projects.rows();
        let shown = projects.iter().filter(|row| only.is_empty() || row["name"] == only);
        let planned: f64 = shown.map(|row| row["planned"].parse().unwrap_or(0.0)).sum();
        let worked = sheet::time(worked);
        self.lbl_total.text = if planned > 0.0 {
            let planned = sheet::time((planned * 60.0).round() as i64);
            format!("{worked} of {planned} planned")
        } else {
            format!("{worked} worked")
        };
    }

    // ---- the picture of the week ----

    /// One column for each day, with a piece for each project.
    pub(super) fn paint_week(&self, canvas: &mut Canvas) {
        let rows = self.ds_days.rows();
        let projects = self.ds_projects.rows();
        let colour = |name: &str| {
            let project = projects.iter().find(|row| row["name"] == name);
            let own = project.and_then(|row| sheet::colour(&row["color"]));
            own.map_or(DIM, |[r, g, b]| rgb(r, g, b))
        };
        let days: Vec<String> = (0..7).map(|at| self.data.week.day(at)).collect();
        let of = |day: &str| -> i64 {
            let day = rows.iter().filter(|row| row["day"] == day);
            day.map(|row| minutes(&row["total"])).sum()
        };
        let most = days.iter().map(|day| of(day)).max().unwrap_or(0).max(60);

        canvas.set_font_size(9.0);
        let mut x = 0.0;
        for row in projects.iter() {
            let name = row["name"].as_str();
            if !rows.iter().any(|row| row["project"] == name) {
                continue;
            }
            canvas.set_fill_style(colour(name));
            canvas.fill_round_rect(x, 3.0, 10.0, 10.0, 3.0);
            canvas.set_fill_style(DIM);
            canvas.fill_text(name, x + 16.0, 0.0);
            x += canvas.measure_text(name) + 34.0;
        }

        let (top, floor) = (42.0, canvas.height() - 20.0);
        let step = canvas.width() / 7.0;
        let wide = (step * 0.5).min(56.0);
        canvas.set_text_align(TextAlign::Center);
        for (at, day) in days.iter().enumerate() {
            let middle = step * (at as f32 + 0.5);
            let mut y = floor;
            for row in rows.iter().filter(|row| row["day"] == *day) {
                let tall = (floor - top) * minutes(&row["total"]) as f32 / most as f32;
                canvas.set_fill_style(colour(&row["project"]));
                // a thin gap keeps two projects of near colours apart
                canvas.fill_rect(middle - wide / 2.0, y - tall, wide, (tall - 1.0).max(1.0));
                y -= tall;
            }
            let worked = of(day);
            if worked > 0 {
                canvas.set_fill_style(TEXT);
                canvas.fill_text(&sheet::time(worked), middle, y - 17.0);
            }
            canvas.set_fill_style(DIM);
            let name = format!("{} {}", DAYS[at], sheet::day_of_month(day));
            canvas.fill_text(&name, middle, floor + 4.0);
        }
        canvas.set_fill_style(LINE);
        canvas.fill_rect(0.0, floor, canvas.width(), 1.0);
    }

    // ---- the export ----

    pub(super) fn export(&mut self) {
        let rows = self.ds_entries.rows();
        if rows.is_empty() {
            self.toast1.show("There is nothing in this week to export.");
            return;
        }
        self.dlg_export.file_name = format!("time-sheet-{}.csv", self.data.week.day(0));
        if !self.dlg_export.execute() {
            return;
        }
        let mut text = sheet::csv_line(&["Day", "Started", "Project", "Note", "Time", "Hours"]);
        for row in rows.iter() {
            let worked = minutes(&row["minutes"]);
            text += &sheet::csv_line(&[
                &row["day"],
                &row["started"],
                &row["project"],
                &row["note"],
                &sheet::time(worked),
                &format!("{:.2}", worked as f64 / 60.0),
            ]);
        }
        let file = self.dlg_export.file_name.clone();
        // the mark makes a spreadsheet read the accents
        let said = match std::fs::write(&file, format!("\u{FEFF}{text}")) {
            Ok(()) => format!("{} entries exported.", rows.len()),
            Err(why) => format!("The file was not written: {why}"),
        };
        self.toast1.show(said);
    }
}

/// Puts `names` in the list of `combo`.
fn offer(combo: &mut ComboBox, names: &[String]) {
    let mut items = Strings::new();
    for name in names {
        items.push(name.as_str());
    }
    combo.items = items;
}
