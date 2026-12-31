//! `crawrad-host` — IDE Host API and state model for CrawRAD Studio.
//!
//! Enforces ADR 0044: The single non-visual entry point for querying and mutating IDE state.
//! This crate is strictly non-visual and never depends on `makepad-widgets` or any UI framework.

#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub mod android_tool;
pub mod bookmarks;
pub mod breadcrumb;
pub mod breakpoints;
pub mod conflict_lens;
pub mod data_explorer;
pub mod data_tool;
pub mod dataset_columns;
pub mod debug;
pub mod debug_panel;
pub mod demos_tool;
pub mod design_rows;
pub mod disk_watch;
pub mod document;
pub mod editor_chords;
pub mod editor_footer;
pub mod editor_tabs;
pub mod find;
pub mod flow_doc;
pub mod flow_field;
pub mod flow_piece;
pub mod flow_tool;
pub mod history;
pub mod history_view;
pub mod hover_card;
pub mod inline_values;
pub mod line_blame;
pub mod line_edits;
pub mod link_pick;
pub mod navigation;
pub mod problems;
pub mod quick_open;
pub mod recovery;
pub mod references;
pub mod rename;
pub mod schema_snapshot;
pub mod source_control;
pub mod source_control_tool;
pub mod team_lints;
pub mod templates_tool;
pub mod ui_scale;
pub mod word_motion;

pub use bookmarks::{BookmarkSync, Bookmarks};
pub use breakpoints::{Breakpoints, ViewSync};
use crawrad_doc::Doc;
use crawrad_ir::NodeId;
use crawrad_note::note;
use crawrad_project::kept_read::KeptRead;
pub use debug::{Debug, DebugEvent, Phase};
pub use problems::Problems;

// ---------------------------------------------------------------------------
// ViewCenter
// ---------------------------------------------------------------------------

#[note("viewcenter")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewCenter {
    /// The visual designer canvas.
    #[default]
    Design,
    /// The form shown as text (`.designer.rs`). Activated by `Alt+F12`.
    FormSource,
    /// The unit source file where handlers live. Activated by `F12`.
    Code,
    /// The local history view for the active file.
    History,
    /// The Sizes preview tab.
    Sizes,
    /// The Translations tab.
    Translations,
    /// The Welcome page: the recent projects, with no form in front.
    Welcome,
    /// The game flow canvas of a `.crawflow` file.
    Flow,
}

impl ViewCenter {
    /// The visual designer canvas is in front (designer keys act only then).
    pub fn is_design(self) -> bool {
        self == Self::Design
    }

    #[note("viewcenter-is-text")]
    pub fn is_text(self) -> bool {
        matches!(self, Self::FormSource | Self::Code)
    }

    /// **Which of the two text views shows this centre.**
    ///
    /// Pure, and about two types that are both outside the shell: it was a
    /// `match` in `crawrad-ide/src/ide_app/source.rs`, where it cost the
    /// shell's line ratchet and could not be reached by anything else.
    #[note("viewcenter-to-center-view")]
    pub fn to_center_view(self) -> crawrad_project::source::CenterView {
        use crawrad_project::source::CenterView;
        match self {
            Self::Code | Self::History => CenterView::Code,
            Self::FormSource
            | Self::Design
            | Self::Sizes
            | Self::Translations
            | Self::Welcome
            | Self::Flow => CenterView::FormSource,
        }
    }

    #[note("viewcenter-as-str")]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Design => "design",
            Self::FormSource => "form_source",
            Self::Code => "code",
            Self::History => "history",
            Self::Sizes => "sizes",
            Self::Translations => "translations",
            Self::Welcome => "welcome",
            Self::Flow => "flow",
        }
    }

    #[note("viewcenter-design-tab-label")]
    pub fn design_tab_label(self) -> &'static str {
        match self {
            Self::FormSource => "Design Code",
            Self::Design
            | Self::Code
            | Self::History
            | Self::Sizes
            | Self::Translations
            | Self::Welcome
            | Self::Flow => "Design",
        }
    }

    #[note("viewcenter-toggle-code")]
    pub fn toggle_code(self) -> Self {
        match self {
            Self::Code => Self::Design,
            Self::Design
            | Self::FormSource
            | Self::History
            | Self::Sizes
            | Self::Translations
            | Self::Welcome
            | Self::Flow => Self::Code,
        }
    }

    /// Where the Design tab leads: the form source stays, a flow with no form
    /// stays the flow (its own tab lights "Design" too), anything else designs.
    #[note("viewcenter-design-tab")]
    pub fn design_tab(self, flow_only: bool) -> Self {
        match self {
            Self::FormSource => Self::FormSource,
            _ if flow_only => Self::Flow,
            _ => Self::Design,
        }
    }

    #[note("viewcenter-toggle-form-source")]
    pub fn toggle_form_source(self) -> Self {
        match self {
            Self::FormSource => Self::Design,
            Self::Design
            | Self::Code
            | Self::History
            | Self::Sizes
            | Self::Translations
            | Self::Welcome
            | Self::Flow => Self::FormSource,
        }
    }
}

// ---------------------------------------------------------------------------
// HostModel
// ---------------------------------------------------------------------------

/// A form open in the strip: its document, and the file it came from.
///
/// The path is what tells two tabs apart and what keeps a file from opening
/// twice; it is `None` for a form that has never been saved.
/// One row of the strip of tabs, as `HostModel::strip` builds it.
#[note("hostmodel-strip-row")]
#[derive(Clone, Debug, PartialEq)]
pub struct StripRow {
    /// What the tab reads, icon included.
    pub label: String,
    /// Unsaved work, which is what the tab's X shows.
    pub dirty: bool,
    /// A form carries Designer AND Code; a loose file carries only Code.
    pub is_form: bool,
}

/// What a click on a strip row means.
#[note("hostmodel-strip-click")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StripClick {
    /// The form at this position in `forms()`.
    Form(usize),
    /// The loose file at this position in the shell's own tab list.
    File(usize),
}

/// The name a form's tab reads: its file stem, or the document's own root.
fn form_label(f: &OpenForm) -> String {
    f.path
        .as_deref()
        .and_then(std::path::Path::file_stem)
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| f.doc.ir().root.clone())
}

#[note("hostmodel-openform")]
pub struct OpenForm {
    pub doc: Doc,
    pub path: Option<PathBuf>,
    /// The revision at which THIS form was last saved, which decides its own
    /// `saved` / `modified` badge.
    ///
    /// The shell held one of these beside its one document. With a tab each, two
    /// forms have independent saved states, and a single field would have told
    /// the person their saved form was modified the moment the other one changed.
    pub saved_revision: u64,
    /// The previous form rectangle, for the anchors and alignment pass - also per
    /// form, since each is resized on its own.
    pub previous_rect: Option<crawrad_ir::Rect>,
}

/// Outcome reported to the shell after [`HostModel::rename_form_handler`].
#[derive(Debug, Default, PartialEq, Eq)]
pub struct HandlerRenameApplied {
    pub unit: PathBuf,
    pub buf_key: Option<PathBuf>,
    pub buffer: Option<String>,
    pub disk: Option<String>,
}

#[note("hostmodel")]
#[derive(Default)]
pub struct HostModel {
    /// The forms open in the strip, in the order their tabs are drawn.
    ///
    /// The IDE used to hold ONE form, so opening a second one replaced the first
    /// and the person lost their place. A tab per form is what the designer has
    /// always promised and what the strip above the canvas now shows.
    forms: Vec<OpenForm>,
    /// Which form's tab is in front. `None` when none is open.
    ///
    /// `doc()` answers for THIS one, so the hundred callers that ask the host for
    /// "the document" keep asking exactly as before: what changed is how many
    /// there can be, not how one is reached.
    front: Option<usize>,
    /// Which panel is in front (design canvas, form-as-text, or code editor).
    center: ViewCenter,
    /// Path of the file currently shown in the editor, if any.
    active_path: Option<PathBuf>,
    /// In-memory edits keyed by canonical file path (unsaved changes).
    editor_buffers: BTreeMap<PathBuf, String>,
    breakpoints: Breakpoints,
    bookmarks: Bookmarks,
    debug: Debug,
    /// A file a rename changed while it was not in front: its text from
    /// before, so the editor can replay the rename as ONE undo step when the
    /// file is shown.
    undo_bases: BTreeMap<PathBuf, String>,
    /// The columns of the open form's bound datasets.
    dataset_columns: dataset_columns::DatasetColumns,
    /// The first rows of the open form's bound grids.
    design_rows: design_rows::DesignRows,
    /// Background runner for team rules, SARIF analyzers, and baseline filtering.
    team_lints: team_lints::TeamLints,
    /// The forms of the project as they are on disk, for `project_forms`.
    forms_on_disk: RefCell<KeptRead<Vec<(PathBuf, crawrad_ir::Document)>>>,
}

impl HostModel {
    // -----------------------------------------------------------------------
    // Construction
    // -----------------------------------------------------------------------

    #[note("hostmodel-new")]
    pub fn new() -> Self {
        Self::default()
    }

    #[note("hostmodel-with-doc")]
    pub fn with_doc(doc: Doc) -> Self {
        Self {
            forms: vec![OpenForm {
                doc,
                path: None,
                saved_revision: 0,
                previous_rect: None,
            }],
            front: Some(0),
            ..Self::default()
        }
    }

    // -----------------------------------------------------------------------
    // Document (doc + selection) — unchanged from PR 1
    // -----------------------------------------------------------------------

    #[note("hostmodel-doc")]
    pub fn doc(&self) -> Option<&Doc> {
        self.forms.get(self.front?).map(|f| &f.doc)
    }

    #[note("hostmodel-doc-mut")]
    pub fn doc_mut(&mut self) -> Option<&mut Doc> {
        let i = self.front?;
        self.forms.get_mut(i).map(|f| &mut f.doc)
    }

    #[note("hostmodel-set-doc")]
    pub fn set_doc(&mut self, doc: Option<Doc>) {
        match (doc, self.front) {
            // Replacing what is in front: the tab stays, its document changes.
            (Some(d), Some(i)) => self.forms[i].doc = d,
            // Nothing in front yet, so this opens the first tab.
            (Some(d), None) => {
                self.forms.push(OpenForm {
                    doc: d,
                    path: None,
                    saved_revision: 0,
                    previous_rect: None,
                });
                self.front = Some(self.forms.len() - 1);
            }
            // `None` closes the tab in front and leaves the others alone. It used
            // to mean "no document at all", which was the same thing when there
            // could only be one.
            (None, Some(i)) => {
                self.forms.remove(i);
                self.front = self.front_after_removing(i);
            }
            (None, None) => {}
        }
    }

    /// Which tab comes forward when the one at `removed` has just gone.
    ///
    /// The neighbour on the right, as every editor does, falling back to the one
    /// on the left at the end of the strip, and to nothing when the strip empties.
    fn front_after_removing(&self, removed: usize) -> Option<usize> {
        if self.forms.is_empty() {
            None
        } else if removed < self.forms.len() {
            Some(removed)
        } else {
            Some(self.forms.len() - 1)
        }
    }

    // -----------------------------------------------------------------------
    // The strip: many forms, one in front
    // -----------------------------------------------------------------------

    #[note("hostmodel-forms")]
    pub fn forms(&self) -> &[OpenForm] {
        &self.forms
    }

    #[note("hostmodel-front")]
    pub fn front(&self) -> Option<usize> {
        self.front
    }

    #[note("hostmodel-open-form")]
    pub fn open_form(&mut self, doc: Doc, path: Option<PathBuf>) -> usize {
        self.remember_front_path();
        self.active_path.clone_from(&path);
        // A form already open comes forward instead of opening twice: two tabs
        // of one file would each hold their own edits, and saving would decide
        // between them silently.
        if let Some(p) = path.as_ref()
            && let Some(i) = self.forms.iter().position(|f| f.path.as_ref() == Some(p))
        {
            self.forms[i].doc = doc;
            self.front = Some(i);
            return i;
        }
        self.forms.push(OpenForm {
            doc,
            path,
            saved_revision: 0,
            previous_rect: None,
        });
        let i = self.forms.len() - 1;
        self.front = Some(i);
        i
    }

    /// One row of the strip the person clicks.
    ///
    /// The forms come first and the loose files after. They are genuinely
    /// different things - a form carries a Designer AND a Code page, a loose
    /// `.rs` carries only Code - which is why they live in different lists. One
    /// strip is what a PERSON reads, so they are joined here, where the forms
    /// are, and the shell only draws what this says.
    #[note("hostmodel-strip")]
    pub fn strip(&self, files: &[(String, bool)]) -> Vec<StripRow> {
        let mut rows: Vec<StripRow> = self
            .forms
            .iter()
            .map(|f| StripRow {
                label: format!("\u{1FA9F} {}", form_label(f)),
                dirty: f.doc.revision() != f.saved_revision || self.has_unsaved_code(f),
                is_form: true,
            })
            .collect();
        rows.extend(files.iter().map(|(label, dirty)| StripRow {
            label: label.clone(),
            dirty: *dirty,
            is_form: false,
        }));
        rows
    }

    /// Whether the code behind `form`, which has no tab of its own, waits to be
    /// saved.
    fn has_unsaved_code(&self, form: &OpenForm) -> bool {
        let code = form.path.as_ref().map(|p| p.with_extension("rs"));
        code.is_some_and(|c| self.edited_text(&c).is_some())
    }

    /// Which row of `strip` is lit, given which loose file is active.
    ///
    /// A form is lit only while the centre is showing one: with the editor up the
    /// lit tab is the file's, so the strip never lights two at once.
    #[note("hostmodel-strip-front")]
    pub fn strip_front(&self, active_file: Option<usize>) -> Option<usize> {
        if self.center() == ViewCenter::Code {
            active_file.map(|i| self.forms.len() + i).or(self.front)
        } else {
            self.front
        }
    }

    /// What a click on row `i` of the strip means.
    ///
    /// The shell asks instead of subtracting: the boundary is a fact about how
    /// many forms are open, and that fact lives here.
    #[note("hostmodel-strip-target")]
    pub fn strip_target(&self, i: usize) -> StripClick {
        if i < self.forms.len() {
            StripClick::Form(i)
        } else {
            StripClick::File(i - self.forms.len())
        }
    }

    #[note("hostmodel-bring-to-front")]
    pub fn bring_to_front(&mut self, i: usize) -> bool {
        if i >= self.forms.len() {
            return false;
        }
        self.remember_front_path();
        self.front = Some(i);
        self.active_path = self.forms[i].path.clone();
        true
    }

    /// The active path is the file of the form in front, and Save writes to it:
    /// a form leaving the front takes it along, and the next one brings its own.
    fn remember_front_path(&mut self) {
        if let Some(f) = self.front.and_then(|i| self.forms.get_mut(i)) {
            f.path.clone_from(&self.active_path);
        }
    }

    /// Closes every form, saved or not: the project they are of is closing.
    pub fn close_every_form(&mut self) {
        self.forms.clear();
        self.front = None;
        self.active_path = None;
    }

    /// Whether any open form has work that is not on disk.
    pub fn any_form_dirty(&self) -> bool {
        (0..self.forms.len()).any(|i| self.is_form_dirty(i))
    }

    /// What would be lost by leaving now: the one file by its path, or several
    /// by their names, at most three of them.
    pub fn unsaved_summary(&self) -> String {
        let forms = self.forms.iter().enumerate();
        let mut files: Vec<PathBuf> = forms
            .filter(|(i, _)| self.is_form_dirty(*i))
            .map(|(i, f)| match self.active_file() {
                Some(active) if self.front == Some(i) => active.to_path_buf(),
                _ => f.path.clone().unwrap_or_else(|| form_label(f).into()),
            })
            .collect();
        files.extend(self.open_file_paths());
        files.sort();
        if let [only] = files.as_slice() {
            return only.display().to_string();
        }
        let shown = files.iter().take(3);
        let mut lines: Vec<String> = shown
            .map(|f| f.file_name().unwrap_or(f.as_os_str()).display().to_string())
            .collect();
        if files.len() > lines.len() {
            lines.push(format!("and {} more", files.len() - lines.len()));
        }
        lines.join("\n")
    }

    /// Whether the form at `i` has work that is not on disk.
    pub fn is_form_dirty(&self, i: usize) -> bool {
        self.forms
            .get(i)
            .is_some_and(|f| f.doc.revision() != f.saved_revision)
    }

    /// Whether what is at `path`, a file or a folder, has work that is not on
    /// disk; a form counts the code beside it.
    pub fn has_unsaved(&self, path: &Path) -> bool {
        let unit = path.with_extension("rs");
        let is_form = path.extension().is_some_and(|e| e == "crawform");
        let here = |p: &Path| p.starts_with(path) || (is_form && p == unit);
        self.editor_buffers.keys().any(|p| here(p))
            || (0..self.forms.len())
                .any(|i| self.is_form_dirty(i) && self.forms[i].path.as_deref().is_some_and(here))
    }

    /// Lets go of what is open on `path`, a file or a folder that is no longer
    /// there; `true` when a form was.
    pub fn forget(&mut self, path: &Path) -> bool {
        self.editor_buffers.retain(|p, _| !p.starts_with(path));
        let gone = |f: &OpenForm| f.path.as_deref().is_some_and(|p| p.starts_with(path));
        let mut any = false;
        while let Some(i) = self.forms.iter().position(gone) {
            any |= self.close_form(i);
        }
        any
    }

    #[note("hostmodel-close-form")]
    pub fn close_form(&mut self, i: usize) -> bool {
        if i >= self.forms.len() {
            return false;
        }
        self.remember_front_path();
        self.forms.remove(i);
        // Closing a tab BEHIND the one in front must not change which form the
        // person is looking at, so the index follows its form instead of staying
        // put. This is the bug every tab strip is born with.
        self.front = match self.front {
            Some(f) if f > i => Some(f - 1),
            Some(f) if f == i => self.front_after_removing(i),
            other => other,
        };
        self.active_path = self
            .front
            .and_then(|f| self.forms.get(f))
            .and_then(|f| f.path.clone());
        true
    }

    #[note("hostmodel-saved-revision")]
    pub fn saved_revision(&self) -> u64 {
        self.front
            .and_then(|i| self.forms.get(i))
            .map_or(0, |f| f.saved_revision)
    }

    #[note("hostmodel-set-saved-revision")]
    pub fn set_saved_revision(&mut self, revision: u64) {
        if let Some(i) = self.front
            && let Some(f) = self.forms.get_mut(i)
        {
            f.saved_revision = revision;
        }
    }

    #[note("hostmodel-previous-rect")]
    pub fn previous_rect(&self) -> Option<crawrad_ir::Rect> {
        self.front
            .and_then(|i| self.forms.get(i))
            .and_then(|f| f.previous_rect)
    }

    #[note("hostmodel-set-previous-rect")]
    pub fn set_previous_rect(&mut self, rect: Option<crawrad_ir::Rect>) {
        if let Some(i) = self.front
            && let Some(f) = self.forms.get_mut(i)
        {
            f.previous_rect = rect;
        }
    }

    /// Updates `previous_rect` from the front document's root node.
    #[note("hostmodel-sync-previous-rect")]
    pub fn sync_previous_rect(&mut self) {
        let rect = self
            .doc()
            .and_then(|d| d.ir().node(&d.ir().root))
            .and_then(|n| n.rect());
        self.set_previous_rect(rect);
    }

    #[note("hostmodel-close-all-forms")]
    pub fn close_all_forms(&mut self) {
        self.forms.clear();
        self.front = None;
    }

    #[note("hostmodel-probe-dataset-columns")]
    pub fn probe_dataset_columns(&mut self, project_dir: Option<&Path>) {
        // The fields are reached directly, not through `doc()`: that method
        // borrows the whole host, and the two caches below are other fields of
        // it. Disjoint field borrows are allowed; a method call is not.
        if let Some(i) = self.front
            && let Some(form) = self.forms.get(i)
        {
            let doc = &form.doc;
            self.dataset_columns
                .ensure(doc.ir(), doc.revision(), project_dir);
            self.design_rows
                .ensure(doc.ir(), doc.revision(), project_dir);
        }
    }

    #[note("hostmodel-dataset-columns")]
    pub fn dataset_columns(
        &self,
        project_dir: Option<&Path>,
        id: &str,
    ) -> Option<Result<Vec<String>, String>> {
        let doc = self.doc()?;
        self.dataset_columns.answer(doc.ir(), project_dir, id)
    }

    /// **What *Add all fields* adds to `node`**: the field names and their
    /// kinds. A grid over a dataset that keeps persistent fields takes those,
    /// in their order, with no database (#126 stage 4); another grid takes
    /// the rows it shows, and a dataset's own fields come from the table it
    /// reads. `None` while the table is not known yet.
    pub fn fields_to_add(
        &self,
        project_dir: Option<&Path>,
        node: &str,
    ) -> Option<(Vec<String>, Vec<String>)> {
        let doc = self.doc()?.ir();
        let kept = doc
            .node(node)
            .and_then(|grid| crawrad_ir::design_rows::grid_binding(doc, grid))
            .and_then(|b| b.dataset)
            .map(|ds| crawrad_ir::field::FieldDescriptor::of_dataset_named(doc, ds))
            .filter(|fields| !fields.is_empty());
        if let Some(fields) = kept {
            let kinds = fields
                .iter()
                .map(|(_, f)| f.field_type.name().to_string())
                .collect();
            return Some((fields.into_iter().map(|(_, f)| f.name).collect(), kinds));
        }
        if let Some(rows) = self.design_rows.rows(doc, project_dir, node) {
            return Some((rows.columns().to_vec(), rows.kinds().to_vec()));
        }
        let fields = self.dataset_columns.fields(doc, project_dir, node)?;
        let kinds = fields
            .iter()
            .map(|f| f.field_type.name().to_string())
            .collect();
        Some((fields.into_iter().map(|f| f.name).collect(), kinds))
    }

    /// Takes a snapshot of the open form's database schema through `crawrad-dbprobe`
    /// and writes it into `member` as `portadb-schema.json`, returning a status message.
    pub fn refresh_schema_snapshot(&self, member: Option<&Path>) -> String {
        let Some(doc) = self.doc() else {
            return "schema snapshot: no form open".to_string();
        };
        let Some(member) = member else {
            return "schema snapshot: no project".to_string();
        };
        let Some(exe) = crate::dataset_columns::probe_next_to_the_ide() else {
            return format!(
                "schema snapshot: {}",
                crate::dataset_columns::PROBE_NOT_FOUND
            );
        };
        schema_snapshot::refresh(doc.ir(), member, &exe)
    }

    #[note("hostmodel-design-rows")]
    pub fn design_rows(
        &self,
        project_dir: Option<&Path>,
    ) -> BTreeMap<crawrad_ir::NodeId, crawrad_ir::design_rows::GridRows> {
        let Some(doc) = self.doc().map(|d| d.ir()) else {
            return BTreeMap::new();
        };
        doc.nodes
            .keys()
            .filter_map(|id| Some((id.clone(), self.design_rows.rows(doc, project_dir, id)?)))
            .collect()
    }

    #[note("hostmodel-pump-dataset-columns")]
    pub fn pump_dataset_columns(&mut self) -> bool {
        let columns = self.dataset_columns.pump();
        self.design_rows.pump() || columns
    }

    /// Starts running team lints, SARIF analyzers, and baseline filtering for
    /// `member` in the background.
    pub fn start_team_lints(&mut self, member: Option<&Path>, cargo: &[problems::Diagnostic]) {
        // Code that does not compile has nothing to add: the rules and the
        // analyzers wait for a build without errors.
        let failed = cargo
            .iter()
            .any(|d| d.severity == crawrad_project::diagnostics_model::Severity::Error);
        if !failed {
            self.team_lints.start(member, cargo);
        }
    }

    /// Returns the completed team lint diagnostics once when the background task
    /// finishes.
    pub fn pump_team_lints(&mut self) -> Option<Vec<problems::Diagnostic>> {
        self.team_lints.pump()
    }

    #[note("hostmodel-has-doc")]
    pub fn has_doc(&self) -> bool {
        self.doc().is_some()
    }

    #[note("hostmodel-selection")]
    pub fn selection(&self) -> &[NodeId] {
        self.doc().map(|d| d.selection()).unwrap_or(&[])
    }

    #[note("hostmodel-set-selection")]
    pub fn set_selection(&mut self, selection: Vec<NodeId>) {
        if let Some(doc) = self.doc_mut() {
            doc.select(selection);
        }
    }

    #[note("hostmodel-select-one")]
    pub fn select_one(&mut self, id: impl Into<NodeId>) {
        if let Some(doc) = self.doc_mut() {
            doc.select_one(id);
        }
    }

    #[note("hostmodel-breakpoints")]
    pub fn breakpoints(&self) -> &Breakpoints {
        &self.breakpoints
    }

    pub fn breakpoints_mut(&mut self) -> &mut Breakpoints {
        &mut self.breakpoints
    }

    #[note("hostmodel-bookmarks")]
    pub fn bookmarks(&self) -> &Bookmarks {
        &self.bookmarks
    }

    pub fn bookmarks_mut(&mut self) -> &mut Bookmarks {
        &mut self.bookmarks
    }

    #[note("hostmodel-sync-breakpoint-view")]
    pub fn sync_breakpoint_view(
        &mut self,
        file: &std::path::Path,
        view_owner: Option<&std::path::Path>,
        view_lines: &[usize],
    ) -> ViewSync {
        let step = self.breakpoints.sync_view(file, view_owner, view_lines);
        if step == ViewSync::Pulled {
            let sources = self.breakpoints.sources(file);
            self.debug.send(crawrad_dap::Command::SetBreakpoints(
                file.to_path_buf(),
                sources,
            ));
        }
        step
    }

    #[note("hostmodel-set-breakpoints-from-outside")]
    pub fn set_breakpoints_from_outside(&mut self, file: &std::path::Path, lines: &[u32]) {
        self.breakpoints
            .set_lines_from_outside(file, lines.iter().copied());
        let key = breakpoints::file_key(file);
        let sources = self.breakpoints.sources(&key);
        self.debug
            .send(crawrad_dap::Command::SetBreakpoints(key, sources));
    }

    #[note("hostmodel-debug-state-json")]
    pub fn debug_state_json(&self) -> serde_json::Value {
        let mut state = self.debug.snapshot();
        state["breakpoints"] = self.breakpoints_json();
        state
    }

    #[note("hostmodel-set-breakpoints-json")]
    pub fn set_breakpoints_json(
        &mut self,
        args: &serde_json::Value,
        root: Option<&std::path::Path>,
    ) -> Result<serde_json::Value, String> {
        let (Some(path), Some(lines)) = (args["path"].as_str(), args["lines"].as_array()) else {
            return Err("needs 'path' and 'lines'".into());
        };
        let path = std::path::PathBuf::from(path);
        let file = match root {
            Some(root) if !path.is_absolute() => root.join(path),
            _ => path,
        };
        let lines: Vec<u32> = lines
            .iter()
            .filter_map(serde_json::Value::as_u64)
            .filter_map(|l| u32::try_from(l).ok())
            .collect();
        self.set_breakpoints_from_outside(&file, &lines);
        Ok(self.breakpoints_json())
    }

    #[note("hostmodel-breakpoints-json")]
    pub fn breakpoints_json(&self) -> serde_json::Value {
        serde_json::Value::Object(
            self.breakpoints
                .files()
                .map(|(file, lines)| (file.display().to_string(), serde_json::json!(lines)))
                .collect(),
        )
    }

    #[note("hostmodel-debug")]
    pub fn debug(&self) -> &Debug {
        &self.debug
    }

    pub fn debug_mut(&mut self) -> &mut Debug {
        &mut self.debug
    }

    /// Ends the program that is being debugged; `false` when there is none.
    pub fn end_debug(&mut self) -> bool {
        self.debug.is_active() && self.debug.send(crawrad_dap::Command::Stop)
    }

    #[note("hostmodel-clear-selection")]
    pub fn clear_selection(&mut self) {
        if let Some(doc) = self.doc_mut() {
            doc.clear_selection();
        }
    }

    // -----------------------------------------------------------------------
    // View center — PR 2
    // -----------------------------------------------------------------------

    #[note("hostmodel-center")]
    pub fn center(&self) -> ViewCenter {
        self.center
    }

    #[note("hostmodel-set-center")]
    pub fn set_center(&mut self, center: ViewCenter) {
        self.center = center;
    }

    // -----------------------------------------------------------------------
    // Active file path — PR 2
    // -----------------------------------------------------------------------

    #[note("hostmodel-active-file")]
    pub fn active_file(&self) -> Option<&Path> {
        self.active_path.as_deref()
    }

    #[note("hostmodel-set-active-file")]
    pub fn set_active_file(&mut self, path: Option<PathBuf>) {
        self.active_path = path;
    }

    // -----------------------------------------------------------------------
    // Editor buffers (in-memory unsaved edits) — PR 2
    // -----------------------------------------------------------------------

    #[note("hostmodel-is-dirty")]
    pub fn is_dirty(&self) -> bool {
        !self.editor_buffers.is_empty()
    }

    #[note("hostmodel-unsaved")]
    pub fn unsaved(&self, editable: Option<&Path>, saved_revision: u64) -> (bool, bool) {
        let form = self.doc().is_some_and(|d| d.revision() != saved_revision);
        let file = editable.is_some_and(|f| self.buffer(f).is_some());
        let behind = (0..self.forms.len()).any(|i| self.front != Some(i) && self.is_form_dirty(i));
        (file || form, form || behind || self.is_dirty())
    }

    #[note("hostmodel-open-file-paths")]
    pub fn open_file_paths(&self) -> Vec<PathBuf> {
        self.editor_buffers.keys().cloned().collect()
    }

    #[note("hostmodel-read-text")]
    pub fn read_text(&self, path: &Path, key: &str) -> Result<String, (&'static str, String)> {
        if let Some(text) = self.buffer(path).or_else(|| self.buffer_by_key(key)) {
            return Ok(text.to_string());
        }
        let shown = path.display();
        if !path.is_file() {
            let said = format!("File '{shown}' not found in editor tabs or on disk.");
            return Err(("file-not-found", said));
        }
        std::fs::read_to_string(path)
            .map_err(|e| ("io-error", format!("Failed to read file '{shown}': {e}")))
    }

    /// The file in front of the person: the active tab's, or the form being drawn.
    pub fn front_file<'a>(&'a self, tabs: &'a editor_tabs::EditorTabs) -> Option<&'a Path> {
        match self.center().is_text() {
            true => tabs.active_file(),
            false => self.active_file(),
        }
    }

    /// Every file open in the IDE, once: the tabs, the form and its code, and what is
    /// beside.
    pub fn open_files<'a>(&'a self, tabs: &'a editor_tabs::EditorTabs) -> Vec<&'a Path> {
        let mut open: Vec<&Path> = tabs.files().iter().map(PathBuf::as_path).collect();
        let more = self.editor_buffers.keys().map(PathBuf::as_path);
        open.extend(
            more.chain(self.active_file())
                .chain(tabs.module_unit())
                .chain(tabs.beside()),
        );
        let mut seen = std::collections::BTreeSet::new();
        open.retain(|p| seen.insert(*p));
        open
    }

    #[note("hostmodel-open-files-json")]
    pub fn open_files_json(&self, tabs: &editor_tabs::EditorTabs) -> serde_json::Value {
        let front = self.front_file(tabs);
        let files: Vec<serde_json::Value> = (self.open_files(tabs).into_iter())
            .map(|p| {
                serde_json::json!({
                    "path": p.display().to_string().replace('\\', "/"),
                    "is_active": front == Some(p),
                    "is_beside": tabs.beside() == Some(p),
                    "is_dirty": self.buffer(p).is_some(),
                })
            })
            .collect();
        let count = files.len();
        serde_json::json!({ "open_files": files, "count": count })
    }

    #[note("hostmodel-buffer")]
    pub fn buffer(&self, path: &Path) -> Option<&str> {
        self.editor_buffers.get(path).map(String::as_str)
    }

    #[note("hostmodel-edited-text")]
    pub fn edited_text(&self, path: &Path) -> Option<String> {
        self.buffer_by_key(&path.to_string_lossy())
            .map(String::from)
    }

    #[note("hostmodel-buffer-by-key")]
    pub fn buffer_by_key(&self, key: &str) -> Option<&str> {
        let needle = key.replace('\\', "/");
        let needle = needle.trim_start_matches("./");
        self.editor_buffers.iter().find_map(|(p, text)| {
            let k = p.to_string_lossy().replace('\\', "/");
            if k.trim_start_matches("./") == needle {
                Some(text.as_str())
            } else {
                None
            }
        })
    }

    #[note("hostmodel-set-buffer")]
    pub fn set_buffer(&mut self, path: PathBuf, content: String) {
        self.editor_buffers.insert(path, content);
    }

    #[note("hostmodel-remove-buffer")]
    pub fn remove_buffer(&mut self, path: &Path) -> Option<String> {
        self.editor_buffers.remove(path)
    }

    #[note("hostmodel-save-buffers")]
    pub fn save_buffers(
        &mut self,
        write: &mut dyn FnMut(&Path, &str) -> Result<(), String>,
    ) -> Vec<(PathBuf, Result<(), String>)> {
        let mut report = Vec::new();
        for (path, text) in &self.editor_buffers {
            report.push((path.clone(), write(path, text)));
        }
        for (path, outcome) in &report {
            if outcome.is_ok() {
                self.editor_buffers.remove(path);
            }
        }
        report
    }

    #[note("hostmodel-set-buffer-undoable")]
    pub fn set_buffer_undoable(&mut self, path: PathBuf, before: String, after: String) {
        self.undo_bases.entry(path.clone()).or_insert(before);
        self.editor_buffers.insert(path, after);
    }

    #[note("hostmodel-take-undo-base")]
    pub fn take_undo_base(&mut self, path: &Path) -> Option<String> {
        self.undo_bases.remove(path)
    }

    #[note("hostmodel-editor-buffers")]
    pub fn editor_buffers(&self) -> &BTreeMap<PathBuf, String> {
        &self.editor_buffers
    }

    #[note("hostmodel-editor-edits")]
    pub fn editor_edits(&self) -> impl Iterator<Item = (&Path, &str)> {
        let buffers = self.editor_buffers.iter();
        buffers.map(|(file, text)| (file.as_path(), text.as_str()))
    }

    #[note("hostmodel-editor-buffers-mut")]
    pub fn editor_buffers_mut(&mut self) -> &mut BTreeMap<PathBuf, String> {
        &mut self.editor_buffers
    }

    /// Renames `old` to `new` in the active form's unit on disk and in its
    /// unsaved editor buffer (if any), updating `HostModel`'s buffer map.
    pub fn rename_form_handler(
        &mut self,
        member: &Path,
        old: &str,
        new: &str,
        blocked: impl FnOnce(&Path) -> bool,
    ) -> Result<Option<HandlerRenameApplied>, String> {
        let Some(form) = self.active_file().map(Path::to_path_buf) else {
            return Ok(None);
        };
        let unit = crawrad_project::source::unit_path(&form);
        if blocked(&unit) {
            return Ok(None);
        }
        let buf_key = self
            .open_file_paths()
            .into_iter()
            .find(|p| crate::references::same_file(p, &unit));
        let unsaved = buf_key
            .as_deref()
            .and_then(|p| self.buffer(p))
            .map(str::to_owned);
        let outcome = crawrad_project::generator::rename_handler(
            member,
            &unit,
            unsaved.as_deref(),
            old,
            new,
            &|p| self.edited_text(p),
        )?;
        if let (Some(buf), Some(key)) = (outcome.buffer.as_ref(), buf_key.as_ref()) {
            self.set_buffer(key.clone(), buf.clone());
        }
        Ok(Some(HandlerRenameApplied {
            unit,
            buf_key,
            buffer: outcome.buffer,
            disk: outcome.disk,
        }))
    }

    /// Returns `(path, display_name)` for the active form's generated `.designer.rs` file.
    pub fn form_designer_file(&self) -> (PathBuf, String) {
        let suffix = crawrad_project::source::DESIGNER_SUFFIX;
        let active = self.active_file();
        let stem = active
            .and_then(|p| p.file_stem().and_then(|s| s.to_str()))
            .unwrap_or_else(|| {
                self.doc()
                    .map(|d| d.ir().root.as_str())
                    .unwrap_or("form_main")
            });
        let file = active
            .and_then(|p| p.parent().map(|dir| dir.join(format!("{stem}{suffix}"))))
            .unwrap_or_else(|| {
                self.workspace_root()
                    .unwrap_or_default()
                    .join("src")
                    .join(format!("{stem}{suffix}"))
            });
        let display = file
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| format!("{stem}{suffix}"));
        (file, display)
    }

    /// Returns the base form's companion unit (`<base>.rs`) when the active form inherits one.
    pub fn inherited_base_unit(&self) -> Option<PathBuf> {
        let base = self.doc()?.ir().inherits()?;
        Some(self.active_file()?.with_file_name(format!("{base}.rs")))
    }

    #[note("hostmodel-project-forms")]
    pub fn project_forms(&self) -> Vec<(String, crawrad_ir::Document)> {
        let stem = |p: &Path| {
            let n = p.file_name().map(|n| n.to_string_lossy().to_string());
            n.unwrap_or_default()
                .trim_end_matches(".crawform")
                .to_string()
        };
        let open = self.active_file().map(Path::to_path_buf);
        let mut forms: Vec<(String, crawrad_ir::Document)> = Vec::new();
        if let (Some(p), Some(d)) = (&open, self.doc()) {
            forms.push((stem(p), d.ir().clone()));
        }
        let mut files = Vec::new();
        let mut dirs: Vec<PathBuf> = self.workspace_root().into_iter().collect();
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                let p = entry.path();
                let skip = p.file_name().is_some_and(|n| n == "target" || n == ".git");
                if p.is_dir() && !skip {
                    dirs.push(p);
                } else if p.extension().is_some_and(|e| e == "crawform") {
                    files.push(p);
                }
            }
        }
        let read = self.forms_on_disk.borrow_mut().of(files, |files| {
            let load = |p: &PathBuf| Some((p.clone(), crawrad_ir::Document::load(p).ok()?));
            files.iter().filter_map(load).collect()
        });
        let in_front =
            |p: &Path| (open.as_deref()).is_some_and(|o| crate::references::same_file(o, p));
        forms.extend(
            read.into_iter()
                .filter(|(p, _)| !in_front(p))
                .map(|(p, doc)| (stem(&p), doc)),
        );
        forms
    }

    pub fn workspace_root(&self) -> Option<PathBuf> {
        let mut cur = self.active_path.as_ref()?.as_path();
        // A file that is gone, with its folder or not, is still not a folder
        let is_file = cur.is_file() || (!cur.exists() && cur.extension().is_some());
        if is_file && let Some(parent) = cur.parent() {
            cur = parent;
        }
        let mut check = cur;
        loop {
            if check.join("Cargo.toml").exists() {
                return Some(check.to_path_buf());
            }
            match check.parent() {
                Some(p) => check = p,
                None => break,
            }
        }
        Some(cur.to_path_buf())
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crawrad_doc::Transaction;
    use crawrad_doc::command::Command;
    use crawrad_ir::{Node, Rect};

    fn make_test_document() -> Doc {
        let mut document = crawrad_ir::Document::new("form_main", "Form");
        let mut btn = Node::new("btn_ok", "Button");
        btn.set_rect(Rect::new(10.0, 10.0, 80.0, 28.0));
        document.add_child("form_main", btn).unwrap();
        Doc::new(document)
    }

    #[test]
    fn host_model_initial_empty_state() {
        let host = HostModel::new();
        assert!(host.doc().is_none());
        assert!(!host.has_doc());
        assert!(host.selection().is_empty());
        assert_eq!(host.center(), ViewCenter::Design);
        assert!(host.active_file().is_none());
        assert!(!host.is_dirty());
        assert!(host.open_file_paths().is_empty());
    }

    #[test]
    fn host_model_with_doc_reads_document_and_selection() {
        let doc = make_test_document();
        let mut host = HostModel::with_doc(doc);

        assert!(host.has_doc());
        assert_eq!(host.doc().unwrap().ir().nodes.len(), 2);
        assert_eq!(host.selection().len(), 0);

        // Select btn_ok
        let btn_id = "btn_ok".to_string();
        host.set_selection(vec![btn_id.clone()]);
        assert_eq!(host.selection(), &[btn_id]);

        // Clear selection
        host.clear_selection();
        assert!(host.selection().is_empty());
    }

    #[test]
    fn host_model_doc_mut_applies_transaction() {
        let doc = make_test_document();
        let mut host = HostModel::with_doc(doc);

        let tx = Transaction::user("move button").with(Command::SetRect {
            node: "btn_ok".into(),
            rect: Rect::new(50.0, 50.0, 100.0, 30.0),
        });

        let applied = host.doc_mut().unwrap().apply(tx).unwrap();
        assert_eq!(applied.revision, 1);
        assert_eq!(host.doc().unwrap().revision(), 1);

        let node = host.doc().unwrap().ir().node("btn_ok").unwrap();
        assert_eq!(node.rect().unwrap().x, 50.0);
        assert_eq!(node.rect().unwrap().y, 50.0);
    }

    #[test]
    fn host_model_set_doc_replaces_and_clears() {
        let mut host = HostModel::new();
        assert!(!host.has_doc());

        let doc = make_test_document();
        host.set_doc(Some(doc));
        assert!(host.has_doc());

        host.set_doc(None);
        assert!(!host.has_doc());
        assert!(host.selection().is_empty());
    }

    #[test]
    fn host_model_center_defaults_to_design() {
        let host = HostModel::new();
        assert_eq!(host.center(), ViewCenter::Design);
    }

    #[test]
    fn host_model_center_set_and_read() {
        let mut host = HostModel::new();
        host.set_center(ViewCenter::Code);
        assert_eq!(host.center(), ViewCenter::Code);
        host.set_center(ViewCenter::FormSource);
        assert_eq!(host.center(), ViewCenter::FormSource);
    }

    #[test]
    fn host_model_active_file_set_and_read() {
        let mut host = HostModel::new();
        assert!(host.active_file().is_none());

        let path = PathBuf::from("/project/src/main.rs");
        host.set_active_file(Some(path.clone()));
        assert_eq!(host.active_file(), Some(path.as_path()));

        host.set_active_file(None);
        assert!(host.active_file().is_none());
    }

    #[test]
    fn a_renamed_file_keeps_its_text_from_before_once() {
        let mut host = HostModel::new();
        let p = PathBuf::from("enc.rs");
        host.set_buffer_undoable(p.clone(), "area(1)".into(), "size(1)".into());
        host.set_buffer_undoable(p.clone(), "size(1)".into(), "len(1)".into());
        assert_eq!(host.buffer(&p), Some("len(1)"));
        assert_eq!(host.take_undo_base(&p).as_deref(), Some("area(1)"));
        assert_eq!(host.take_undo_base(&p), None);
    }

    #[test]
    fn save_buffers_writes_each_and_a_failed_one_stays_dirty() {
        let mut host = HostModel::new();
        host.set_buffer(PathBuf::from("a.rs"), "fn a() {}".into());
        host.set_buffer(PathBuf::from("b.rs"), "fn b() {}".into());
        host.set_buffer(PathBuf::from("c.rs"), "fn c() {}".into());
        let mut written = Vec::new();
        let report = host.save_buffers(&mut |p, t| match p.ends_with("b.rs") {
            true => Err("disk full".into()),
            false => {
                written.push((p.to_path_buf(), t.to_string()));
                Ok(())
            }
        });
        assert_eq!(
            written,
            vec![
                (PathBuf::from("a.rs"), "fn a() {}".to_string()),
                (PathBuf::from("c.rs"), "fn c() {}".to_string()),
            ]
        );
        assert_eq!(report.len(), 3);
        assert_eq!(report[1], (PathBuf::from("b.rs"), Err("disk full".into())));
        assert_eq!(host.open_file_paths(), vec![PathBuf::from("b.rs")]);
        assert_eq!(host.buffer(Path::new("b.rs")), Some("fn b() {}"));
        assert!(host.save_buffers(&mut |_, _| Ok(())).len() == 1 && !host.is_dirty());
    }

    #[test]
    fn host_model_editor_buffers_dirty_state() {
        let mut host = HostModel::new();
        assert!(!host.is_dirty());

        let path = PathBuf::from("/project/src/main.rs");
        host.set_buffer(path.clone(), "fn main() {}".to_string());
        assert!(host.is_dirty());
        assert_eq!(host.buffer(&path), Some("fn main() {}"));

        let removed = host.remove_buffer(&path);
        assert_eq!(removed, Some("fn main() {}".to_string()));
        assert!(!host.is_dirty());
    }

    /// Save follows the file in front and the form; Save All, every buffer.
    #[test]
    fn unsaved_lights_save_for_the_file_in_front_and_save_all_for_any() {
        let mut host = HostModel::with_doc(make_test_document());
        let (front, other) = (PathBuf::from("a.rs"), PathBuf::from("b.rs"));
        assert_eq!(host.unsaved(Some(&front), 0), (false, false));
        host.set_buffer(other.clone(), "fn b() {}".into());
        assert_eq!(host.unsaved(Some(&front), 0), (false, true));
        host.set_buffer(front.clone(), "fn a() {}".into());
        assert_eq!(host.unsaved(Some(&front), 0), (true, true));
        host.remove_buffer(&front);
        host.remove_buffer(&other);
        let tx = Transaction::user("move").with(Command::SetRect {
            node: "btn_ok".into(),
            rect: Rect::new(5.0, 5.0, 80.0, 28.0),
        });
        host.doc_mut().unwrap().apply(tx).unwrap();
        assert_eq!(host.unsaved(None, 0), (true, true));
        assert_eq!(host.unsaved(None, 1), (false, false));
    }

    #[test]
    fn host_model_buffer_by_key_canonical() {
        let mut host = HostModel::new();
        let path = PathBuf::from("src/main.rs");
        host.set_buffer(path, "content".to_string());

        assert_eq!(host.buffer_by_key("src/main.rs"), Some("content"));
        assert_eq!(host.buffer_by_key("./src/main.rs"), Some("content"));
        assert!(host.buffer_by_key("src/lib.rs").is_none());
    }

    /// Proves that `is_dirty` becomes `true` after an edit via `set_buffer`.
    ///
    /// Simulates the Replace All path:
    ///   `find.rs` calls `host.set_buffer(arq, novo_texto)` →
    ///   `tool_project_info` reads `host.is_dirty()` → must return `true`.
    ///
    /// **Mutation test**: remove the `host.set_buffer(...)` call and this
    /// test turns red — ensuring there is no write left forgotten.
    #[test]
    fn host_model_is_dirty_after_set_buffer_replace_all() {
        let mut host = HostModel::new();
        let path = PathBuf::from("/project/src/lib.rs");

        // Clean state before
        assert!(!host.is_dirty(), "host must be clean before any edit");

        // Simulates Replace All: writes new text into the buffer
        host.set_buffer(path.clone(), "fn replaced() {}".to_string());

        // PROOF: is_dirty is true afterwards
        assert!(
            host.is_dirty(),
            "is_dirty must be true after set_buffer (Replace All). \
             If it failed, Replace All is not calling host.set_buffer."
        );
        assert_eq!(host.buffer(&path), Some("fn replaced() {}"));
    }

    /// Proves that `active_file` and `workspace_root` are populated after
    /// `set_active_file` — simulates the New Project workflow.
    ///
    /// **Mutation test**: remove the `host.set_active_file(...)` call and
    /// this test turns red — ensuring New Project does not end up without
    /// `active_file` and without `workspace_root`.
    #[test]
    fn host_model_active_file_after_new_project() {
        let mut host = HostModel::new();

        // Empty state before
        assert!(
            host.active_file().is_none(),
            "active_file must be None before New Project"
        );

        // Simulates New Project: sets the main file
        let main_rs = PathBuf::from("/project/src/main.rs");
        host.set_active_file(Some(main_rs.clone()));

        // PROOF: active_file is populated
        assert_eq!(
            host.active_file(),
            Some(main_rs.as_path()),
            "active_file must be Some after set_active_file (New Project). \
             If it failed, new_project.rs is not calling host.set_active_file."
        );
    }

    /// Proves that `ViewCenter::is_text()` and the toggles work correctly.
    #[test]
    fn view_center_methods() {
        assert!(!ViewCenter::Design.is_text());
        assert!(ViewCenter::Code.is_text());
        assert!(ViewCenter::FormSource.is_text());
        assert!(!ViewCenter::History.is_text());
        assert!(!ViewCenter::Welcome.is_text());
        assert_eq!(ViewCenter::Welcome.as_str(), "welcome");
        assert_eq!(ViewCenter::Welcome.toggle_code(), ViewCenter::Code);

        assert_eq!(ViewCenter::Design.toggle_code(), ViewCenter::Code);
        assert_eq!(ViewCenter::Code.toggle_code(), ViewCenter::Design);
        assert_eq!(ViewCenter::FormSource.toggle_code(), ViewCenter::Code);
        assert_eq!(ViewCenter::History.toggle_code(), ViewCenter::Code);

        assert_eq!(
            ViewCenter::Design.toggle_form_source(),
            ViewCenter::FormSource
        );
        assert_eq!(
            ViewCenter::FormSource.toggle_form_source(),
            ViewCenter::Design
        );
        assert_eq!(
            ViewCenter::Code.toggle_form_source(),
            ViewCenter::FormSource
        );
        assert_eq!(
            ViewCenter::History.toggle_form_source(),
            ViewCenter::FormSource
        );

        assert_eq!(ViewCenter::FormSource.design_tab_label(), "Design Code");
        assert_eq!(ViewCenter::Design.design_tab_label(), "Design");
        assert_eq!(ViewCenter::Code.design_tab_label(), "Design");
        assert_eq!(ViewCenter::History.design_tab_label(), "Design");
        assert!(!ViewCenter::Sizes.is_text());
        assert_eq!(ViewCenter::Sizes.as_str(), "sizes");
        assert_eq!(ViewCenter::Sizes.toggle_code(), ViewCenter::Code);
        assert_eq!(
            ViewCenter::Sizes.toggle_form_source(),
            ViewCenter::FormSource
        );
        assert_eq!(ViewCenter::Sizes.design_tab_label(), "Design");
        assert_eq!(ViewCenter::History.as_str(), "history");
    }
}

#[cfg(test)]
#[path = "test/form_strip/test.rs"]
mod form_strip_test;

#[cfg(test)]
#[path = "test/fields_to_add/test.rs"]
mod fields_to_add_test;

#[cfg(test)]
#[path = "test/data_explorer/test.rs"]
mod data_explorer_test;

#[cfg(test)]
#[path = "test/data_tool/test.rs"]
mod data_tool_test;

#[cfg(test)]
#[path = "test/data_connect/test.rs"]
mod data_connect_test;

#[cfg(test)]
#[path = "test/workspace_root/test.rs"]
mod workspace_root_test;

#[cfg(test)]
#[path = "test/project_forms/test.rs"]
mod project_forms_test;
