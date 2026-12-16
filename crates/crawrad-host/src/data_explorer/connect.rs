//! The "Connect to a database" dialog of the Data Explorer (#298): its state,
//! the test on a worker thread, and saving the connection to the project
//! (`.crawrad/connections.json`, never with the password) and the OS keychain.
//!
//! Every message the dialog has to say goes to its MESSAGES strip, as lines
//! like the query tab's Messages pane; nothing is shown next to a field.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use crawrad_data_explorer::{
    Command, ConnectField, ConnectForm, ConnectKind, ConnectKindView, ConnectView, ConnectionEntry,
    ConnectionOrigin, MessageLine, SavedConnection, Tone, Tree, make_url_absolute, save_saved,
};

use super::{DataExplorer, WorkerResult, wake_ui};

/// The dialog while it is open.
pub(super) struct ConnectState {
    pub(super) form: ConnectForm,
    pub(super) messages: Vec<MessageLine>,
    pub(super) busy: bool,
}

/// The native file picker behind Browse… for a SQLite file.
pub(super) fn default_file_picker(start: Option<&Path>) -> Option<PathBuf> {
    let mut dialog = rfd::FileDialog::new()
        .set_title("Choose a SQLite database")
        .add_filter("SQLite", &["db", "sqlite", "sqlite3"])
        .add_filter("All files", &["*"]);
    if let Some(dir) = start {
        dialog = dialog.set_directory(dir);
    }
    dialog.pick_file()
}

fn kind_of_view(kind: ConnectKindView) -> ConnectKind {
    match kind {
        ConnectKindView::Sqlite => ConnectKind::Sqlite,
        ConnectKindView::Postgres => ConnectKind::Postgres,
        ConnectKindView::MySql => ConnectKind::MySql,
        ConnectKindView::SqlServer => ConnectKind::SqlServer,
    }
}

fn view_of_kind(kind: ConnectKind) -> ConnectKindView {
    match kind {
        ConnectKind::Sqlite => ConnectKindView::Sqlite,
        ConnectKind::Postgres => ConnectKindView::Postgres,
        ConnectKind::MySql => ConnectKindView::MySql,
        ConnectKind::SqlServer => ConnectKindView::SqlServer,
    }
}

fn line(verb: &str, text: String, tone: Tone) -> MessageLine {
    MessageLine {
        at: crawrad_os::clock::local_hh_mm_ss(),
        verb: verb.to_string(),
        text,
        tone,
    }
}

/// The line a finished connection test writes.
pub(super) fn test_line(result: Result<usize, String>, elapsed_ms: u128) -> MessageLine {
    match result {
        Ok(tables) => {
            let noun = if tables == 1 { "table" } else { "tables" };
            line(
                "TEST",
                format!("connected · {tables} {noun} · {elapsed_ms} ms"),
                Tone::Normal,
            )
        }
        Err(e) => line("TEST", e, Tone::Error),
    }
}

/// `file` relative to `project` when it lies inside it, else absolute; always with `/`.
pub(super) fn file_for_project(file: &Path, project: Option<&Path>) -> String {
    let shown = project
        .and_then(|dir| file.strip_prefix(dir).ok())
        .unwrap_or(file);
    shown.to_string_lossy().replace('\\', "/")
}

impl DataExplorer {
    /// Whether the Connect dialog is open.
    pub fn connect_open(&self) -> bool {
        self.connect.is_some()
    }

    pub(super) fn open_connect(&mut self) {
        self.connect = Some(ConnectState {
            form: ConnectForm::default(),
            messages: Vec::new(),
            busy: false,
        });
    }

    /// Applies one of the dialog's commands; other commands are ignored here.
    pub(super) fn apply_connect(&mut self, cmd: Command) {
        match cmd {
            Command::ConnectCancel => self.connect = None,
            Command::ConnectTest => self.test_connect(),
            Command::ConnectSubmit => self.submit_connect(),
            Command::ConnectBrowse => self.browse_connect(),
            cmd => {
                let Some(state) = self.connect.as_mut() else {
                    return;
                };
                let form = &mut state.form;
                match cmd {
                    Command::ConnectSetKind(kind) => form.set_kind(kind_of_view(kind)),
                    Command::ConnectSetRemember(on) => form.remember = on,
                    Command::ConnectSetField { field, value } => {
                        let slot = match field {
                            ConnectField::Name => &mut form.name,
                            ConnectField::File => &mut form.file,
                            ConnectField::Host => &mut form.host,
                            ConnectField::Port => &mut form.port,
                            ConnectField::Database => &mut form.database,
                            ConnectField::User => &mut form.user,
                            ConnectField::Password => &mut form.password,
                        };
                        *slot = value;
                    }
                    _ => {}
                }
            }
        }
    }

    fn connection_names(&self) -> Vec<String> {
        self.connections.iter().map(|c| c.name.clone()).collect()
    }

    fn browse_connect(&mut self) {
        let start = self.project_dir.clone();
        let Some(path) = (self.file_picker)(start.as_deref()) else {
            return;
        };
        let file = file_for_project(&path, start.as_deref());
        if let Some(state) = self.connect.as_mut() {
            if state.form.name.trim().is_empty() {
                state.form.name = path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default();
            }
            state.form.file = file;
        }
    }

    /// The url the probe is given for `form`: relative SQLite files resolved
    /// against the project, the password included.
    fn dial_url_of(&self, form: &ConnectForm) -> String {
        make_url_absolute(&form.dial_url(), self.project_dir.as_deref())
    }

    fn test_connect(&mut self) {
        let names = self.connection_names();
        let Some(state) = self.connect.as_ref() else {
            return;
        };
        if state.busy {
            return;
        }
        if let Err(problem) = state.form.check(&names) {
            if let Some(state) = self.connect.as_mut() {
                state.messages.push(line("CHECK", problem, Tone::Error));
            }
            return;
        }
        let url = self.dial_url_of(&state.form);
        let probe = Arc::clone(&self.probe);
        let tx = self.tx.clone();
        let waker = self.waker;
        if let Some(state) = self.connect.as_mut() {
            state.busy = true;
        }
        std::thread::spawn(move || {
            let started = Instant::now();
            let result = Tree::load(&*probe, &url).map(|tree| tree.tables.len());
            let elapsed_ms = started.elapsed().as_millis();
            let _ = tx.send(WorkerResult::ConnectTest { result, elapsed_ms });
            wake_ui(waker);
        });
    }

    pub(super) fn apply_connect_test(&mut self, result: Result<usize, String>, elapsed_ms: u128) {
        if let Some(state) = self.connect.as_mut() {
            state.busy = false;
            state.messages.push(test_line(result, elapsed_ms));
        }
    }

    /// The checks of a connection about to be added: the form's own, then
    /// that its database is not already in the list under another name (the
    /// list shows one entry per database, so a second one would vanish).
    fn check_new(&self, form: &ConnectForm) -> Result<(), String> {
        form.check(&self.connection_names())?;
        let url = make_url_absolute(&form.url(), self.project_dir.as_deref());
        match self.connections.iter().find(|c| c.url == url) {
            Some(existing) => Err(format!(
                "This database is already connected as \"{}\".",
                existing.name
            )),
            None => Ok(()),
        }
    }

    fn submit_connect(&mut self) {
        let Some(state) = self.connect.as_ref() else {
            return;
        };
        if state.busy {
            return;
        }
        let form = state.form.clone();
        if let Err(problem) = self.check_new(&form) {
            if let Some(state) = self.connect.as_mut() {
                state.messages.push(line("CHECK", problem, Tone::Error));
            }
            return;
        }
        let (url, warning) = self.save_form(&form);
        match warning {
            Some(warning) => {
                if let Some(state) = self.connect.as_mut() {
                    state.messages.push(warning);
                }
            }
            None => self.connect = None,
        }
        self.expand(&url);
    }

    /// Saves `form` (already checked): the project's `connections.json`, the
    /// password in memory and, when asked, in the OS keychain. Returns the
    /// connection's url, without the password, and the warning line to show
    /// when something went wrong after the connection was added.
    fn save_form(&mut self, form: &ConnectForm) -> (String, Option<MessageLine>) {
        let plain = form.url();
        let url = make_url_absolute(&plain, self.project_dir.as_deref());
        let mut warning = None;
        match self.project_dir.clone() {
            Some(dir) => {
                self.saved.push(SavedConnection {
                    name: form.name.trim().to_string(),
                    url: plain,
                    remember: form.remember && form.kind != ConnectKind::Sqlite,
                });
                if let Err(e) = save_saved(&dir, &self.saved) {
                    warning = Some(line(
                        "SAVE",
                        format!("could not write .crawrad/connections.json: {e}"),
                        Tone::Error,
                    ));
                }
            }
            None => {
                self.added.push(plain);
                warning = Some(line(
                    "SAVE",
                    "no project is open: the connection lasts this session only".to_string(),
                    Tone::Warning,
                ));
            }
        }
        if !form.password.is_empty() {
            self.remember_secret(&url, self.dial_url_of(form));
            if form.remember && form.kind != ConnectKind::Sqlite {
                let account = self.keychain_account(form.name.trim());
                if let Err(e) = (self.keychain_store)(&account, &form.password) {
                    warning = Some(line(
                        "KEYCHAIN",
                        format!("could not save the password: {e}"),
                        Tone::Warning,
                    ));
                }
            }
        }
        self.rebuild_connections();
        (url, warning)
    }

    fn remember_secret(&self, url: &str, dial: String) {
        if let Ok(mut secrets) = self.secrets.lock() {
            secrets.insert(url.to_string(), dial);
        }
    }

    /// `<project folder>/<connection name>`, the keychain account of a connection.
    pub(super) fn keychain_account(&self, name: &str) -> String {
        let project = self
            .project_dir
            .as_deref()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        format!("{project}/{name}")
    }

    /// Reads from the keychain the passwords of saved connections that asked
    /// to remember them and are not known yet.
    pub(super) fn load_remembered_secrets(&mut self) {
        let remembered: Vec<(String, String)> = self
            .saved
            .iter()
            .filter(|s| s.remember)
            .map(|s| (s.name.clone(), s.url.clone()))
            .collect();
        for (name, plain) in remembered {
            let url = make_url_absolute(&plain, self.project_dir.as_deref());
            let known = self.secrets.lock().is_ok_and(|s| s.contains_key(&url));
            if known {
                continue;
            }
            let account = self.keychain_account(&name);
            if let Ok(Some(password)) = (self.keychain_load)(&account) {
                let dial = crawrad_data_explorer::with_url_password(&url, &password);
                self.remember_secret(&url, dial);
            }
        }
    }

    /// The dialog as the grid draws it; never carries the password.
    pub(super) fn connect_view(&self) -> Option<ConnectView> {
        let state = self.connect.as_ref()?;
        let form = &state.form;
        Some(ConnectView {
            kind: view_of_kind(form.kind),
            name: form.name.clone(),
            file: form.file.clone(),
            host: form.host.clone(),
            port: form.port.clone(),
            database: form.database.clone(),
            user: form.user.clone(),
            password_set: !form.password.is_empty(),
            remember: form.remember,
            url_preview: form.url(),
            note: form.note().to_string(),
            messages: state.messages.clone(),
            busy: state.busy,
        })
    }

    /// `data.connect`: checks `form`, tests it, and unless `test_only` saves it.
    /// `Ok` carries the url without the password and the lines to report; `Err`
    /// the lines of a refusal (check failure or failed test).
    pub fn connect_blocking(
        &mut self,
        form: &ConnectForm,
        test_only: bool,
    ) -> Result<(String, Vec<MessageLine>), Vec<MessageLine>> {
        if let Err(problem) = form.check(&self.connection_names()) {
            return Err(vec![line("CHECK", problem, Tone::Error)]);
        }
        let started = Instant::now();
        let tested = Tree::load(&*self.probe, &self.dial_url_of(form)).map(|t| t.tables.len());
        let failed = tested.is_err();
        let mut lines = vec![test_line(tested, started.elapsed().as_millis())];
        if failed {
            return Err(lines);
        }
        if test_only {
            return Ok((form.url(), lines));
        }
        if let Err(problem) = self.check_new(form) {
            lines.push(line("CHECK", problem, Tone::Error));
            return Err(lines);
        }
        let (url, warning) = self.save_form(form);
        lines.extend(warning);
        Ok((url, lines))
    }

    /// `data.remove_connection`: drops a saved connection from the project and
    /// forgets its keychain entry. A form's `Connection` component is refused.
    pub fn remove_connection(&mut self, name: &str) -> Result<String, String> {
        let wanted = name.trim();
        // A saved entry is found by its own name even when the list shows the
        // same database under another one, so it can always be removed.
        let saved = self
            .saved
            .iter()
            .find(|s| s.name.trim().eq_ignore_ascii_case(wanted))
            .map(|s| ConnectionEntry {
                name: s.name.trim().to_string(),
                url: make_url_absolute(&s.url, self.project_dir.as_deref()),
                origin: ConnectionOrigin::Saved,
            });
        let entry = saved
            .or_else(|| {
                self.connections
                    .iter()
                    .find(|c| c.name.eq_ignore_ascii_case(wanted))
                    .cloned()
            })
            .ok_or_else(|| format!("no connection named \"{wanted}\""))?;
        match entry.origin {
            ConnectionOrigin::Form => Err(format!(
                "\"{}\" is a Connection component of the form: delete the component in the designer",
                entry.name
            )),
            ConnectionOrigin::Added => {
                self.added
                    .retain(|u| make_url_absolute(u, self.project_dir.as_deref()) != entry.url);
                self.forget_connection(&entry.url);
                Ok(format!("removed \"{}\" (this session)", entry.name))
            }
            ConnectionOrigin::Saved => {
                let before = self.saved.len();
                self.saved
                    .retain(|s| !s.name.trim().eq_ignore_ascii_case(&entry.name));
                if let Some(dir) = self.project_dir.clone()
                    && self.saved.len() != before
                {
                    save_saved(&dir, &self.saved)?;
                }
                (self.keychain_forget)(&self.keychain_account(&entry.name))?;
                self.forget_connection(&entry.url);
                Ok(format!("removed \"{}\" from the project", entry.name))
            }
        }
    }

    /// Rebuilds the list and, unless another connection still shows `url`,
    /// drops its password, schema tree and expansion.
    fn forget_connection(&mut self, url: &str) {
        self.rebuild_connections();
        if self.connections.iter().any(|c| c.url == url) {
            return;
        }
        if let Ok(mut secrets) = self.secrets.lock() {
            secrets.remove(url);
        }
        self.trees.remove(url);
        self.expanded_connections.remove(url);
    }
}
