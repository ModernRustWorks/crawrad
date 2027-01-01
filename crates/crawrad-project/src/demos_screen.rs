//! The **Demos** screen (#610): what it shows, and what each press of it comes to.
//!
//! The window only draws [`DemosScreen::parts`] and passes on what was pressed. The
//! network and the copy run in the background; the list brought last time is on the
//! screen meanwhile.

use std::path::{Path, PathBuf};

use crawrad_os::tasks::{TaskEvent, TaskId, TaskManager};

use crate::demos::{self, Brought, Demo};

/// The groups in the order they are read; one that is not here comes after them.
const GROUP_ORDER: [&str; 6] = ["Games", "Desktop", "Mobile", "Web", "Graphics", "Console"];

/// The row that shows every group.
const ALL: &str = "All";

/// What one press, or an answer from the background, came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Nothing the window has to draw.
    Idle,
    /// Something it shows changed.
    Changed,
    /// The screen is over, with nothing made.
    Closed,
    /// The copy is on the disk, in this folder.
    Copied(PathBuf),
}

/// One row of the groups: its name, how many demos it has, and whether it is the one shown.
pub type GroupRow = (String, usize, bool);

/// One card: name, one line, picture, and whether it is the one picked.
pub type Card = (String, String, PathBuf, bool);

/// The demo picked: name, what it is, what it shows, where it runs, picture.
pub type Detail = (String, String, Vec<String>, String, PathBuf);

/// What the window draws: the groups, the cards, the demo picked, what to say when there is
/// no card, the last line, whether that line is a refusal, and what the main button reads.
pub type DemosParts = (
    Vec<GroupRow>,
    Vec<Card>,
    Option<Detail>,
    Option<String>,
    String,
    bool,
    &'static str,
);

enum Answer {
    Listed(Brought),
    Copied(PathBuf),
}

/// The open screen.
pub struct DemosScreen {
    /// What is typed in the search.
    pub search: String,
    /// The folder the demo picked goes into.
    pub folder: String,
    tag: String,
    url: String,
    cache: PathBuf,
    projects: PathBuf,
    demos: Vec<Demo>,
    group: Option<String>,
    picked: Option<String>,
    note: String,
    /// How many times a list came: the pictures in the cache changed with it.
    edition: usize,
    refusal: String,
    bringing: Option<TaskId>,
    copying: Option<TaskId>,
    /// `Open demo` was pressed while the list was still on its way.
    wants_copy: bool,
    tasks: TaskManager<Answer>,
}

impl DemosScreen {
    /// The screen of the CrawRAD of `version`, with its projects in `projects`: what was
    /// brought last time shows now, and the network is asked for the newest.
    pub fn open(version: &str, projects: &Path) -> Result<Self, String> {
        let tag = demos::tag(version);
        let cache = demos::default_cache(&tag).ok_or("There is no user folder for the demos.")?;
        Ok(Self::open_from(cache, demos::DEMOS_URL, &tag, projects))
    }

    fn open_from(cache: PathBuf, url: &str, tag: &str, projects: &Path) -> Self {
        let mut screen = Self {
            search: String::new(),
            folder: String::new(),
            tag: tag.to_string(),
            url: url.to_string(),
            demos: demos::saved(&cache).unwrap_or_default(),
            cache,
            projects: projects.to_path_buf(),
            group: None,
            picked: None,
            note: String::new(),
            edition: 0,
            refusal: String::new(),
            bringing: None,
            copying: None,
            wants_copy: false,
            tasks: TaskManager::new(),
        };
        screen.pick_a_shown_one();
        screen.bring();
        screen
    }

    /// Asks the network for the list, unless it is already being asked.
    pub fn bring(&mut self) -> Step {
        if self.is_busy() {
            return Step::Idle;
        }
        self.refusal.clear();
        let (cache, url, tag) = (self.cache.clone(), self.url.clone(), self.tag.clone());
        self.bringing = Some(self.tasks.spawn("demos", move |reporter| {
            match demos::bring(&cache, &url, &tag) {
                Ok(brought) => reporter.done(Answer::Listed(brought)),
                Err(why) => reporter.failed(why),
            }
        }));
        Step::Changed
    }

    /// Whether the network or a copy is still working.
    pub fn is_busy(&self) -> bool {
        self.bringing.is_some() || self.copying.is_some()
    }

    /// Whether there is nothing to show and asking again could help.
    pub fn can_retry(&self) -> bool {
        self.demos.is_empty() && !self.is_busy()
    }

    /// What was typed in the search.
    pub fn set_search(&mut self, text: String) -> Step {
        self.search = text;
        self.pick_a_shown_one();
        Step::Changed
    }

    /// The group at `row` of the list was pressed.
    pub fn show_group(&mut self, row: usize) -> Step {
        let Some((name, ..)) = self.groups().into_iter().nth(row) else {
            return Step::Idle;
        };
        self.group = (row > 0).then_some(name);
        self.pick_a_shown_one();
        Step::Changed
    }

    /// The card at `place` was pressed.
    pub fn pick(&mut self, place: usize) -> Step {
        let Some(id) = self.shown().get(place).map(|demo| demo.id.clone()) else {
            return Step::Idle;
        };
        self.take(Some(id));
        Step::Changed
    }

    /// What was typed in the folder.
    pub fn set_folder(&mut self, folder: String) -> Step {
        self.folder = folder;
        self.refusal.clear();
        Step::Changed
    }

    /// The demo goes in a folder of its own inside `parent`.
    pub fn put_in(&mut self, parent: PathBuf) -> Step {
        self.projects = parent;
        self.refusal.clear();
        self.name_the_folder();
        Step::Changed
    }

    /// Where the source of the demo picked is read, in the browser.
    pub fn source(&self) -> Option<String> {
        self.picked().map(demos::source)
    }

    /// `Open demo`: copies the one picked, or says why it cannot.
    pub fn copy(&mut self) -> Step {
        let Some(demo) = self.picked().cloned() else {
            return Step::Idle;
        };
        if self.copying.is_some() || self.wants_copy {
            return Step::Idle;
        }
        let into = PathBuf::from(self.folder.trim());
        if !into.is_absolute() {
            self.refusal = "Choose the folder the demo goes into.".into();
            return Step::Changed;
        }
        self.refusal.clear();
        // The list on its way replaces the files the copy would read.
        self.wants_copy = self.bringing.is_some();
        if self.wants_copy {
            return Step::Changed;
        }
        let cache = self.cache.clone();
        self.copying = Some(self.tasks.spawn("demo", move |reporter| {
            match demos::copy(&cache, &demo, &into) {
                Ok(at) if reporter.is_cancelled() => {
                    // Only what this copy made: the folder was empty or was not there.
                    let _ = std::fs::remove_dir_all(at);
                    reporter.failed("Cancelled: nothing was kept.");
                }
                Ok(at) => reporter.done(Answer::Copied(at)),
                Err(why) => reporter.failed(why),
            }
        }));
        Step::Changed
    }

    /// Cancel: a copy on its way is not kept.
    pub fn cancel(&mut self) -> Step {
        for id in [self.copying, self.bringing].into_iter().flatten() {
            self.tasks.cancel(id);
        }
        Step::Closed
    }

    /// Reads what the background answered since the last call.
    pub fn poll(&mut self) -> Step {
        let mut step = Step::Idle;
        for (id, event) in self.tasks.drain() {
            let listing = self.bringing == Some(id);
            step = Step::Changed;
            match event {
                TaskEvent::Progress(_) => continue,
                TaskEvent::Done(Answer::Copied(at)) => {
                    self.copying = None;
                    return Step::Copied(at);
                }
                TaskEvent::Done(Answer::Listed(brought)) => self.listed(brought),
                TaskEvent::Failed(why) if listing => self.not_brought(&why),
                TaskEvent::Failed(why) => (self.copying, self.refusal) = (None, why),
            }
            if listing {
                self.bringing = None;
                if std::mem::take(&mut self.wants_copy) {
                    self.copy();
                }
            }
        }
        step
    }

    fn listed(&mut self, brought: Brought) {
        self.demos = brought.demos;
        self.edition += 1;
        self.note = if brought.newest {
            let version = self.version();
            format!("CrawRAD {version} has no demos of its own yet: these are the newest ones.")
        } else {
            String::new()
        };
        self.pick_a_shown_one();
    }

    fn not_brought(&mut self, why: &str) {
        if self.demos.is_empty() {
            // The last line is one line: git explains itself in many.
            let why = why
                .lines()
                .find_map(|line| {
                    line.trim()
                        .strip_prefix("fatal: ")
                        .or_else(|| line.trim().strip_prefix("error: "))
                })
                .or_else(|| why.lines().next());
            let why = why.unwrap_or_default();
            self.refusal = format!("The demos could not be brought: {why}");
        } else {
            self.note =
                "The newest demos could not be brought: these are the ones of last time.".into();
        }
    }

    fn version(&self) -> &str {
        self.tag.trim_start_matches('v')
    }

    fn matches(&self, demo: &Demo) -> bool {
        let words = self.search.to_lowercase();
        let shows = demo.shows.join(" ");
        let text = [&demo.name, &demo.group, &demo.summary, &demo.about, &shows];
        let text = text.map(|part| part.to_lowercase()).join(" ");
        words.split_whitespace().all(|word| text.contains(word))
    }

    fn shown(&self) -> Vec<&Demo> {
        let in_group = |demo: &&Demo| self.group.as_ref().is_none_or(|g| *g == demo.group);
        let demos = self.demos.iter().filter(in_group);
        demos.filter(|demo| self.matches(demo)).collect()
    }

    fn picked(&self) -> Option<&Demo> {
        let id = self.picked.as_deref()?;
        self.demos.iter().find(|demo| demo.id == id)
    }

    fn take(&mut self, id: Option<String>) {
        if self.picked != id {
            self.picked = id;
            self.refusal.clear();
            self.name_the_folder();
        }
    }

    /// The one picked stays while its card shows; otherwise the first card is.
    fn pick_a_shown_one(&mut self) {
        let shown = self.shown();
        let stays = |id: &String| shown.iter().any(|demo| demo.id == *id);
        let id = match &self.picked {
            Some(id) if stays(id) => Some(id.clone()),
            _ => shown.first().map(|demo| demo.id.clone()),
        };
        self.take(id);
    }

    /// A folder with the name of the demo that is not taken yet.
    fn name_the_folder(&mut self) {
        let Some(demo) = self.picked() else {
            self.folder.clear();
            return;
        };
        let name = demo.folder.rsplit('/').next().unwrap_or(&demo.id);
        let numbered = (2..).map(|n| self.projects.join(format!("{name}_{n}")));
        let mut names = std::iter::once(self.projects.join(name)).chain(numbered);
        if let Some(free) = names.find(|folder| !folder.exists()) {
            self.folder = free.display().to_string();
        }
    }

    fn groups(&self) -> Vec<GroupRow> {
        let mut found: Vec<GroupRow> = Vec::new();
        for demo in self.demos.iter().filter(|demo| self.matches(demo)) {
            match found.iter_mut().find(|(name, ..)| *name == demo.group) {
                Some((_, count, _)) => *count += 1,
                None => {
                    let shown = self.group.as_ref() == Some(&demo.group);
                    found.push((demo.group.clone(), 1, shown));
                }
            }
        }
        // The one shown stays in the list even when the search leaves it empty.
        if let Some(group) = &self.group
            && !found.iter().any(|(name, ..)| name == group)
        {
            found.push((group.clone(), 0, true));
        }
        let place = |name: &str| GROUP_ORDER.iter().position(|known| *known == name);
        found.sort_by_key(|(name, ..)| place(name).unwrap_or(GROUP_ORDER.len()));
        let all = found.iter().map(|(_, count, _)| count).sum();
        found.insert(0, (ALL.to_string(), all, self.group.is_none()));
        found
    }

    fn nothing_to_show(&self) -> Option<String> {
        if !self.demos.is_empty() {
            let none = self.shown().is_empty();
            return none.then(|| "No demo matches this search.".to_string());
        }
        if self.bringing.is_some() {
            return Some("Bringing the demos…".into());
        }
        Some("There is no demo to show.".into())
    }

    fn last_line(&self) -> String {
        if !self.refusal.is_empty() {
            return self.refusal.clone();
        }
        if !self.note.is_empty() {
            return self.note.clone();
        }
        let from = self.url.trim_start_matches("https://");
        format!("Demos of CrawRAD {}, from {from}", self.version())
    }

    /// Changes when the files of the demos do.
    pub fn edition(&self) -> usize {
        self.edition
    }

    /// What the window draws.
    pub fn parts(&self) -> DemosParts {
        let card = |demo: &Demo| {
            let picked = self.picked.as_ref() == Some(&demo.id);
            let picture = self.cache.join(&demo.picture);
            (demo.name.clone(), demo.summary.clone(), picture, picked)
        };
        let detail = |demo: &Demo| {
            (
                demo.name.clone(),
                demo.about.clone(),
                demo.shows.clone(),
                demo.runs_on.join(", "),
                self.cache.join(&demo.picture),
            )
        };
        let copying = self.copying.is_some() || self.wants_copy;
        (
            self.groups(),
            self.shown().into_iter().map(card).collect(),
            self.picked().map(detail),
            self.nothing_to_show(),
            self.last_line(),
            !self.refusal.is_empty(),
            if copying { "Opening…" } else { "Open demo" },
        )
    }
}

#[cfg(test)]
#[path = "test/demos_screen/test.rs"]
mod tests;
