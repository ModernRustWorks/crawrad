//! View-model for the New Project dialog's Custom Templates mode.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use crate::cargo_template::{CargoTemplate, PlaceholderKind};
use crate::gallery::{self, GalleryEntry};
use crate::installed_templates::{self, Installed};

/// One line of the list or of the questions: three texts.
pub type Line = (String, String, String);

/// One row of the public gallery: `(name, category, description, installed)`.
pub type GalleryLine = (String, String, String, bool);

/// Detail of the selected template: `(title, category, description, tree)`.
pub type Detail = (String, String, String, String);

/// What the view draws: `(rows, selected, questions, gallery_rows, refusal, detail)`,
/// in the shape `CustomTemplatesView::set_view` takes.
pub type Parts = (
    Vec<Line>,
    Option<usize>,
    Vec<Line>,
    Vec<GalleryLine>,
    Option<String>,
    Detail,
);

/// State and actions for browsing, installing, configuring, and creating
/// projects from user-installed `cargo-generate` templates.
#[derive(Debug, Clone)]
pub struct CustomTemplates {
    store: PathBuf,
    installed: Vec<Installed>,
    category_filter: usize,
    selected: Option<usize>,
    answers: BTreeMap<String, String>,
    pub install_text: String,
    refusal: Option<String>,
    gallery_cache: Option<PathBuf>,
    gallery_url: String,
    gallery: Vec<GalleryEntry>,
}

impl CustomTemplates {
    /// Opens `store`, lists installed templates, reads cached gallery, and selects the first if any.
    pub fn open(store: PathBuf) -> Self {
        let gallery_cache = gallery::default_cache();
        Self::open_with(store, gallery_cache, gallery::GALLERY_URL.to_string())
    }

    /// Opens `store` with an explicit gallery cache path and URL.
    pub fn open_with(store: PathBuf, gallery_cache: Option<PathBuf>, gallery_url: String) -> Self {
        let installed = installed_templates::list(&store);
        let gallery = gallery_cache
            .as_deref()
            .and_then(|c| gallery::read_cached(c).ok())
            .unwrap_or_default();
        let mut model = Self {
            store,
            installed,
            category_filter: 0,
            selected: None,
            answers: BTreeMap::new(),
            install_text: String::new(),
            refusal: None,
            gallery_cache,
            gallery_url,
            gallery,
        };
        if !model.installed.is_empty() {
            model.select(0);
        }
        model
    }

    /// Returns `(category_name, count)` pairs for the category list, with `All` first.
    pub fn categories(&self) -> Vec<(String, usize)> {
        let mut out = vec![("All".to_string(), self.installed.len())];
        out.extend(installed_templates::categories(&self.installed));
        out
    }

    /// Returns the active category filter index (`0` = `All`).
    pub fn category_filter(&self) -> usize {
        self.category_filter
    }

    /// Sets the active category filter (`0` = `All`) and keeps selection valid.
    pub fn filter(&mut self, i: usize) {
        let prev_id = self.selected_installed().map(|t| t.id.clone());
        let len = self.categories().len();
        self.category_filter = if i < len { i } else { 0 };
        let visible = self.visible_indices();
        if visible.is_empty() {
            self.selected = None;
            self.answers.clear();
        } else if let Some(id) = prev_id
            && let Some(pos) = visible
                .iter()
                .position(|&real| self.installed[real].id == id)
        {
            self.selected = Some(pos);
        } else {
            self.select(0);
        }
    }

    /// Returns `(rows, selected, questions, gallery_rows, refusal, detail)` for `CustomTemplatesView::set_view`.
    pub fn parts(&self, project_name: &str) -> Parts {
        let (title, description, tree) = self.detail(project_name);
        let detail = (title, self.category(), description, tree);
        (
            self.rows(),
            self.selected(),
            self.questions(),
            self.gallery_rows(),
            self.refusal.clone(),
            detail,
        )
    }

    /// Returns `(name, category, description, installed)` for each entry in the gallery.
    pub fn gallery_rows(&self) -> Vec<GalleryLine> {
        self.gallery
            .iter()
            .map(|e| {
                let installed = self.installed.iter().any(|t| t.id == e.id);
                (
                    e.name.clone(),
                    e.category.clone(),
                    e.description.clone(),
                    installed,
                )
            })
            .collect()
    }

    /// Returns `(name, category, description)` for each visible installed template.
    pub fn rows(&self) -> Vec<(String, String, String)> {
        self.visible_indices()
            .into_iter()
            .map(|idx| {
                let t = &self.installed[idx];
                (t.name.clone(), t.category.clone(), t.description.clone())
            })
            .collect()
    }

    /// Returns the currently selected template index in the filtered list, if any.
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// Selects template `i` in the filtered list and resets `answers` to its placeholder defaults.
    pub fn select(&mut self, i: usize) {
        let Some(real) = self.real_index(i) else {
            self.selected = None;
            self.answers.clear();
            return;
        };
        self.selected = Some(i);
        self.refusal = None;
        self.answers = default_answers(&self.installed[real].path);
    }

    /// Returns `(prompt, current_answer, hint)` for the selected template's placeholders.
    pub fn questions(&self) -> Vec<(String, String, String)> {
        let Some(tpl) = self.open_selected().and_then(Result::ok) else {
            return Vec::new();
        };
        tpl.placeholders()
            .iter()
            .map(|p| {
                let current = self.answers.get(&p.name).cloned().unwrap_or_default();
                let hint = match &p.kind {
                    PlaceholderKind::Bool => "true / false".to_string(),
                    PlaceholderKind::Choice(choices) => choices.join(" / "),
                    PlaceholderKind::Text => String::new(),
                };
                (p.prompt.clone(), current, hint)
            })
            .collect()
    }

    /// Updates the answer for placeholder `i` of the selected template.
    pub fn answer(&mut self, i: usize, text: String) {
        let Some(Ok(tpl)) = self.open_selected() else {
            return;
        };
        if let Some(p) = tpl.placeholders().get(i) {
            self.answers.insert(p.name.clone(), text);
            self.refusal = None;
        }
    }

    /// The selected template's category, for the detail's subtitle; empty
    /// when nothing is selected.
    pub fn category(&self) -> String {
        self.selected_installed()
            .map(|t| t.category.clone())
            .unwrap_or_default()
    }

    /// Returns `(title, description, tree)` for the selected template, or the
    /// `check_answers` refusal in place of the tree when answers are invalid.
    pub fn detail(&self, project_name: &str) -> (String, String, String) {
        let Some(inst) = self.selected_installed() else {
            return (
                "No custom templates installed".to_string(),
                "Install a cargo-generate template from a Git URL or folder below.".to_string(),
                String::new(),
            );
        };
        let tree = match CargoTemplate::open(&inst.path)
            .and_then(|tpl| tpl.preview(project_name, &self.answers))
        {
            Ok(paths) => format_tree(project_name, &paths),
            Err(err) => err,
        };
        (inst.name.clone(), inst.description.clone(), tree)
    }

    /// Runs `f` and keeps its refusal for the screen, as `note` does: every
    /// action the screen forwards goes through here, so no error is dropped.
    pub fn noting(&mut self, f: impl FnOnce(&mut Self) -> Result<(), String>) {
        let r = f(self);
        self.note(r);
    }

    /// Installs from `text` (a Git url or a folder), as the Install box does.
    ///
    /// # Errors
    ///
    /// As [`CustomTemplates::install`].
    pub fn install_from(&mut self, text: String) -> Result<(), String> {
        self.install_text = text;
        self.install()
    }

    /// Installs a template from `install_text` (Git URL or local folder path),
    /// refreshes the list, resets the category filter to All, selects the new
    /// template, and clears `install_text`.
    pub fn install(&mut self) -> Result<(), String> {
        let trimmed = self.install_text.trim();
        if trimmed.is_empty() {
            let err = "Enter a Git URL or folder path.".to_string();
            self.refusal = Some(err.clone());
            return Err(err);
        }
        let result = if installed_templates::is_git_source(trimmed) {
            installed_templates::install_git(&self.store, trimmed, None)
        } else {
            installed_templates::install_folder(&self.store, Path::new(trimmed), None)
        };
        match result {
            Ok(item) => {
                self.finish_install(&item.id);
                self.install_text.clear();
                Ok(())
            }
            Err(err) => {
                self.refusal = Some(err.clone());
                Err(err)
            }
        }
    }

    /// Clones the public gallery into the local cache and updates `gallery`.
    pub fn refresh_gallery(&mut self) -> Result<(), String> {
        self.refusal = Some("Refreshing the gallery…".to_string());
        let Some(cache) = self.gallery_cache.as_deref() else {
            let err = "Could not determine gallery cache folder.".to_string();
            self.refusal = Some(err.clone());
            return Err(err);
        };
        match gallery::refresh(cache, &self.gallery_url) {
            Ok(entries) => {
                self.gallery = entries;
                self.refusal = None;
                Ok(())
            }
            Err(err) => {
                self.refusal = Some(err.clone());
                Err(err)
            }
        }
    }

    /// Installs the gallery template at index `i`, refreshes installed templates, and selects it.
    pub fn install_from_gallery(&mut self, i: usize) -> Result<(), String> {
        let Some(entry) = self.gallery.get(i).cloned() else {
            let err = format!("No gallery template at index {i}.");
            self.refusal = Some(err.clone());
            return Err(err);
        };
        let Some(cache) = self.gallery_cache.as_deref() else {
            let err = "Could not determine gallery cache folder.".to_string();
            self.refusal = Some(err.clone());
            return Err(err);
        };
        match gallery::install(&self.store, cache, &entry) {
            Ok(item) => {
                self.finish_install(&item.id);
                Ok(())
            }
            Err(err) => {
                self.refusal = Some(err.clone());
                Err(err)
            }
        }
    }

    fn finish_install(&mut self, id: &str) {
        self.installed = installed_templates::list(&self.store);
        self.category_filter = 0;
        let idx = self.installed.iter().position(|t| t.id == id).unwrap_or(0);
        if !self.installed.is_empty() {
            self.select(idx);
        }
        self.refusal = None;
    }

    /// Removes the installed template at filtered index `i` and refreshes the list.
    pub fn remove(&mut self, i: usize) -> Result<(), String> {
        let Some(real) = self.real_index(i) else {
            let err = format!("No template at index {i}.");
            self.refusal = Some(err.clone());
            return Err(err);
        };
        let active_cat = (self.category_filter > 0)
            .then(|| {
                self.categories()
                    .get(self.category_filter)
                    .map(|(c, _)| c.clone())
            })
            .flatten();
        let id = self.installed[real].id.clone();
        if let Err(err) = installed_templates::remove(&self.store, &id) {
            self.refusal = Some(err.clone());
            return Err(err);
        }
        self.installed = installed_templates::list(&self.store);
        self.category_filter = active_cat
            .and_then(|name| self.categories().iter().position(|(c, _)| c == &name))
            .unwrap_or(0);
        let visible_len = self.visible_indices().len();
        if visible_len == 0 {
            self.selected = None;
            self.answers.clear();
        } else if let Some(sel) = self.selected {
            if sel == i || sel >= visible_len {
                self.select(i.min(visible_len - 1));
            } else if sel > i {
                self.selected = Some(sel - 1);
            }
        }
        self.refusal = None;
        Ok(())
    }

    /// Validates answers and generates the project into `dest_parent/<project_name>`.
    pub fn create(&self, dest_parent: &Path, project_name: &str) -> Result<PathBuf, String> {
        let Some(inst) = self.selected_installed() else {
            return Err("No custom template selected.".to_string());
        };
        let tpl = CargoTemplate::open(&inst.path)?;
        tpl.check_answers(&self.answers)?;
        let dest = dest_parent.join(project_name);
        tpl.generate(&dest, project_name, &self.answers)?;
        Ok(dest)
    }

    /// Returns the last recorded refusal, if any.
    pub fn refusal(&self) -> Option<&str> {
        self.refusal.as_deref()
    }

    /// Records `Err` as the current refusal, or clears it on `Ok`.
    pub fn note(&mut self, r: Result<(), String>) {
        self.refusal = r.err();
    }

    /// Records a refusal message for display in the view.
    pub fn set_refusal(&mut self, msg: impl Into<String>) {
        self.refusal = Some(msg.into());
    }

    /// Creates a project from `custom` if selected, or returns a refusal.
    pub fn create_from(
        custom: Option<&Self>,
        parent: &Path,
        name: &str,
    ) -> Result<PathBuf, String> {
        custom
            .ok_or_else(|| "No custom template selected.".to_string())?
            .create(parent, name)
    }

    fn visible_indices(&self) -> Vec<usize> {
        if self.category_filter == 0 {
            return (0..self.installed.len()).collect();
        }
        let cats = self.categories();
        let Some((cat_name, _)) = cats.get(self.category_filter) else {
            return (0..self.installed.len()).collect();
        };
        self.installed
            .iter()
            .enumerate()
            .filter(|(_, t)| &t.category == cat_name)
            .map(|(idx, _)| idx)
            .collect()
    }

    fn real_index(&self, filtered_idx: usize) -> Option<usize> {
        self.visible_indices().get(filtered_idx).copied()
    }

    fn selected_installed(&self) -> Option<&Installed> {
        self.selected
            .and_then(|i| self.real_index(i))
            .and_then(|real| self.installed.get(real))
    }

    fn open_selected(&self) -> Option<Result<CargoTemplate, String>> {
        self.selected_installed()
            .map(|inst| CargoTemplate::open(&inst.path))
    }
}

fn default_answers(path: &Path) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    if let Ok(tpl) = CargoTemplate::open(path) {
        for p in tpl.placeholders() {
            if let Some(def) = &p.default {
                map.insert(p.name.clone(), def.clone());
            }
        }
    }
    map
}

#[derive(Default)]
struct TreeNode(BTreeMap<String, TreeNode>);

fn format_tree(project_name: &str, paths: &[PathBuf]) -> String {
    let mut root = TreeNode::default();
    for path in paths {
        let mut cursor = &mut root;
        for comp in path.components() {
            if let Component::Normal(seg) = comp {
                cursor = cursor
                    .0
                    .entry(seg.to_string_lossy().into_owned())
                    .or_default();
            }
        }
    }
    let mut lines = vec![format!("{project_name}/")];
    write_tree_children(&root, "", &mut lines);
    lines.join("\n")
}

fn write_tree_children(node: &TreeNode, prefix: &str, lines: &mut Vec<String>) {
    let len = node.0.len();
    for (idx, (name, child)) in node.0.iter().enumerate() {
        let is_last = idx + 1 == len;
        let branch = if is_last { "└── " } else { "├── " };
        let suffix = if child.0.is_empty() { "" } else { "/" };
        lines.push(format!("{prefix}{branch}{name}{suffix}"));
        if !child.0.is_empty() {
            let next_prefix = format!("{prefix}{}", if is_last { "    " } else { "│   " });
            write_tree_children(child, &next_prefix, lines);
        }
    }
}

#[cfg(test)]
#[path = "test/custom_templates/test.rs"]
mod tests;

/// The New Project dialog's category column: `(names, counts, selected)`.
/// In Custom mode (`custom` is `Some`) the installed templates' categories,
/// `All` first; otherwise the built-in categories, counted from `TEMPLATES`.
pub fn category_column(
    custom: Option<&CustomTemplates>,
    favourites: usize,
    built_in_filter: usize,
) -> (Vec<String>, Vec<String>, usize) {
    match custom {
        Some(c) => {
            let (names, counts) = c
                .categories()
                .into_iter()
                .map(|(name, n)| (name, n.to_string()))
                .unzip();
            (names, counts, c.category_filter())
        }
        None => (
            crate::project_template::CATEGORY_NAMES
                .iter()
                .map(|n| n.to_string())
                .collect(),
            crate::project_template::category_counts(favourites),
            built_in_filter,
        ),
    }
}

/// A click on category `i`: filters the installed templates in Custom mode,
/// or moves the built-in filter. Answers whether anything changed.
pub fn pick_category(
    custom: Option<&mut CustomTemplates>,
    built_in_filter: &mut usize,
    i: usize,
) -> bool {
    match custom {
        Some(c) if c.category_filter() != i => {
            c.filter(i);
            true
        }
        Some(_) => false,
        None if *built_in_filter != i => {
            *built_in_filter = i;
            true
        }
        None => false,
    }
}

/// Label for the template-source toggle button in the New Project dialog.
pub fn source_button_label(source: usize) -> &'static str {
    if source == 1 {
        "Custom Templates ▾"
    } else {
        "Built-in Templates ▾"
    }
}
