//! Gate that derives and verifies the state-properties checklist in
//! `examples/components/state-properties-makepad/README.md`.
//!
//! # Why this gate exists
//!
//! `examples/components/state-properties-makepad/README.md` carries a checklist of every
//! tested component in the example form against the three state properties
//! (`enabled`, `visible`, `readonly`), plus the per-button summary counts. The
//! owner reads this checklist with his eyes to decide what to test next. Kept
//! by hand, it drifted (issue #65): it still claimed `readonly` reached 3
//! components and showed 13 `GAP` cells hours after all thirteen were closed.
//!
//! # What is derived vs. what requires human judgement
//!
//! - **Rows**: read directly from `examples/components/state-properties-makepad/state_properties/src/form_main.crawform`
//!   (every component node except the root `Form` and the three command buttons
//!   wired to `toggle_*`), sorted by component name.
//! - **Offered (`must` / `GAP` / `noise` / `—`)**: answered directly by
//!   `crawrad_registry::Registry::builtin().get(class).prop(property)`.
//! - **Applies for `visible`**: answered directly by `ComponentDesc::visual`.
//! - **Applies for `enabled`**: true for every subject component in the form
//!   (all visual controls and `Timer`).
//! - **Applies for `readonly`**: the ONE human judgement in [`HOLDS_USER_VALUE`]
//!   — does this class hold a value the user can change (anything a dataset
//!   could bind to a field)?
//! - **`inert` on `enabled`**: [`ENABLED_INERT`] — six visual classes whose
//!   `ComponentDesc` carries `enabled` and no field saying whether a disabled
//!   control draws anything visually different. Kept as a short, auditable list
//!   rather than inventing a fragile heuristic over unrelated descriptor fields.
//!
//! # Re-recording
//!
//! When the catalogue, form, or judgement lists change on purpose, re-record
//! the README with:
//!
//! ```text
//! CRAWRAD_BLESS_STATE_CHECKLIST=1 cargo test -p crawrad-doc state_properties_checklist
//! ```

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crawrad_ir::Document;
use crawrad_registry::{ComponentDesc, Registry};

/// Environment variable that re-records the generated checklist in the README
/// (same idiom as `CRAWRAD_BLESS_SHAPES=1` for `shapes.txt`).
pub(super) const BLESS_ENV: &str = "CRAWRAD_BLESS_STATE_CHECKLIST";

/// Relative path from the workspace root to the example form.
pub(super) const FORM_REL_PATH: &str =
    "examples/components/state-properties-makepad/state_properties/src/form_main.crawform";

/// Relative path from the workspace root to the checklist README.
pub(super) const README_REL_PATH: &str = "examples/components/state-properties-makepad/README.md";

/// Start marker delimiting the generated checklist table inside the README.
pub(super) const BEGIN_MARKER: &str = "<!-- BEGIN GENERATED STATE_PROPERTIES_CHECKLIST — do not edit by hand; bless with CRAWRAD_BLESS_STATE_CHECKLIST=1 cargo test -p crawrad-doc state_properties_checklist -->";

/// End marker delimiting the generated checklist table inside the README.
pub(super) const END_MARKER: &str = "<!-- END GENERATED STATE_PROPERTIES_CHECKLIST -->";

/// The three state properties checked across every component in the example.
pub(super) const PROPERTIES: [&str; 3] = ["enabled", "visible", "readonly"];

/// **The human judgement for `readonly`**: classes that hold a value the user
/// can change (anything a dataset could bind to a field).
///
/// Kept sorted and duplicate-free so a person can read and argue with one list
/// instead of re-deriving every cell of the checklist by hand.
pub(super) const HOLDS_USER_VALUE: &[&str] = &[
    "CheckBox",
    "CheckListBox",
    "Chips",
    "ColorBox",
    "ComboBox",
    "DateTimePicker",
    "Edit",
    "Grid",
    "MaskEdit",
    "Memo",
    "MultiSelect",
    "RadioButton",
    "RadioGroup",
    "SpinEdit",
    "Toggle",
    "TrackBar",
];

/// Visual classes that carry `enabled` in the catalogue but draw nothing that
/// looks visually different when disabled (no text to grey, no hover, no press).
///
/// `ComponentDesc` has no field encoding visual disabled affordances: `Badge`
/// has `Props::caption` and `Events::MOUSE_CLICK`, `Splitter` has
/// `Events::MOVED`, and `ProgressBar` has no caption yet is `must`. Listing
/// these six explicitly avoids inventing an accidental rule over unrelated
/// descriptor fields.
pub(super) const ENABLED_INERT: &[&str] =
    &["Badge", "Bevel", "Image", "PaintBox", "Shape", "Splitter"];

/// Verdict for a single `(component, property)` cell in the checklist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Verdict {
    /// Property applies here and the catalogue offers it.
    Must,
    /// Property applies here and the catalogue does not offer it.
    Gap,
    /// Property does not apply here, yet the catalogue offers it.
    Noise,
    /// Offered and applicable, but draws nothing that could look different.
    Inert,
    /// Does not apply, and the catalogue correctly does not offer it.
    NotApplicable,
}

impl Verdict {
    /// Markdown cell representation used in the README checklist table.
    pub(super) fn as_markdown(self) -> &'static str {
        match self {
            Self::Must => "**must**",
            Self::Gap => "`GAP`",
            Self::Noise => "`noise`",
            Self::Inert => "inert",
            Self::NotApplicable => "—",
        }
    }
}

/// One derived row of the state-properties checklist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ChecklistRow {
    pub component: String,
    pub class: String,
    pub enabled: Verdict,
    pub visible: Verdict,
    pub readonly: Verdict,
    pub offers_enabled: bool,
    pub offers_visible: bool,
    pub offers_readonly: bool,
}

impl ChecklistRow {
    pub(super) fn verdict(&self, property: &str) -> Verdict {
        match property {
            "enabled" => self.enabled,
            "visible" => self.visible,
            "readonly" => self.readonly,
            other => panic!("unknown state property `{other}`"),
        }
    }
}

/// One parsed row from the README checklist table on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DiskRow {
    pub component: String,
    pub class: String,
    pub cells: [String; 3],
}

/// Workspace root directory (`crates/crawrad-doc/../..`).
pub(super) fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// Derives the verdict for one `(ComponentDesc, property)` pair.
pub(super) fn derive_verdict(desc: &ComponentDesc, property: &str) -> Verdict {
    let offered = desc.prop(property).is_some();
    let applies = match property {
        "enabled" => true,
        "visible" => desc.visual,
        "readonly" => HOLDS_USER_VALUE.contains(&desc.class),
        other => panic!("unknown state property `{other}`"),
    };
    if property == "enabled" && offered && applies && ENABLED_INERT.contains(&desc.class) {
        return Verdict::Inert;
    }
    match (applies, offered) {
        (true, true) => Verdict::Must,
        (true, false) => Verdict::Gap,
        (false, true) => Verdict::Noise,
        (false, false) => Verdict::NotApplicable,
    }
}

/// Derives all checklist rows from the example form and the built-in catalogue.
pub(super) fn derive_rows(
    doc: &Document,
    registry: &Registry,
) -> Result<Vec<ChecklistRow>, String> {
    let mut subject_nodes: Vec<(&str, &str, &str)> = doc
        .nodes
        .values()
        .filter(|node| node.id != doc.root)
        .filter(|node| {
            !node
                .events
                .get("on_click")
                .is_some_and(|handler| handler.starts_with("toggle_"))
        })
        .map(|node| (node.name(), node.id.as_str(), node.class.as_str()))
        .collect();

    subject_nodes.sort_by(|a, b| a.0.cmp(b.0).then_with(|| a.1.cmp(b.1)));

    let mut rows = Vec::with_capacity(subject_nodes.len());
    for (component, _id, class) in subject_nodes {
        let desc = registry.get(class).ok_or_else(|| {
            format!("component `{component}` has unknown catalogue class `{class}`")
        })?;
        rows.push(ChecklistRow {
            component: component.to_string(),
            class: desc.class.to_string(),
            enabled: derive_verdict(desc, "enabled"),
            visible: derive_verdict(desc, "visible"),
            readonly: derive_verdict(desc, "readonly"),
            offers_enabled: desc.prop("enabled").is_some(),
            offers_visible: desc.prop("visible").is_some(),
            offers_readonly: desc.prop("readonly").is_some(),
        });
    }
    Ok(rows)
}

/// Counts how many subject components carry each state property in the catalogue.
pub(super) fn offered_counts(rows: &[ChecklistRow]) -> [(&'static str, usize); 3] {
    let enabled = rows.iter().filter(|r| r.offers_enabled).count();
    let visible = rows.iter().filter(|r| r.offers_visible).count();
    let readonly = rows.iter().filter(|r| r.offers_readonly).count();
    [
        ("enabled", enabled),
        ("visible", visible),
        ("readonly", readonly),
    ]
}

/// Renders the Markdown checklist table (without surrounding markers).
pub(super) fn render_table(rows: &[ChecklistRow]) -> String {
    let mut out = String::new();
    out.push_str("| component | class | enabled | visible | readonly |\n");
    out.push_str("|---|---|---|---|---|\n");
    for row in rows {
        let _ = writeln!(
            out,
            "| `{}` | {} | {} | {} | {} |",
            row.component,
            row.class,
            row.enabled.as_markdown(),
            row.visible.as_markdown(),
            row.readonly.as_markdown(),
        );
    }
    out
}

/// Extracts the generated block between [`BEGIN_MARKER`] and [`END_MARKER`].
fn extract_generated_block(readme: &str) -> Result<(&str, &str, &str), String> {
    let start = readme
        .find(BEGIN_MARKER)
        .ok_or_else(|| format!("missing start marker `{BEGIN_MARKER}` in `{README_REL_PATH}`"))?;
    let body_start = start + BEGIN_MARKER.len();
    let after_start = &readme[body_start..];
    let after_start = after_start.strip_prefix('\n').unwrap_or(after_start);
    let end_rel = after_start
        .find(END_MARKER)
        .ok_or_else(|| format!("missing end marker `{END_MARKER}` in `{README_REL_PATH}`"))?;
    let prefix = &readme[..start];
    let body = &after_start[..end_rel];
    let suffix = &after_start[end_rel + END_MARKER.len()..];
    Ok((prefix, body, suffix))
}

/// Parses Markdown table rows from the checklist block.
fn parse_disk_rows(block: &str) -> Result<Vec<DiskRow>, String> {
    let mut lines = block.lines();
    let header = lines.next().unwrap_or_default().trim();
    if header != "| component | class | enabled | visible | readonly |" {
        return Err(format!("unexpected checklist header: `{header}`"));
    }
    let sep = lines.next().unwrap_or_default().trim();
    if sep != "|---|---|---|---|---|" {
        return Err(format!("unexpected checklist separator: `{sep}`"));
    }

    let mut rows = Vec::new();
    for (idx, raw) in lines.enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let inner = line
            .strip_prefix('|')
            .and_then(|s| s.strip_suffix('|'))
            .ok_or_else(|| format!("malformed checklist row {}: `{line}`", idx + 3))?;
        let parts: Vec<&str> = inner.split('|').map(str::trim).collect();
        if parts.len() != 5 {
            return Err(format!(
                "checklist row {} expected 5 columns, got {}: `{line}`",
                idx + 3,
                parts.len()
            ));
        }
        let component = parts[0]
            .strip_prefix('`')
            .and_then(|s| s.strip_suffix('`'))
            .unwrap_or(parts[0])
            .to_string();
        rows.push(DiskRow {
            component,
            class: parts[1].to_string(),
            cells: [
                parts[2].to_string(),
                parts[3].to_string(),
                parts[4].to_string(),
            ],
        });
    }
    Ok(rows)
}

/// Parses the `| Toggle <prop> | \`<prop>\` | <N> components... |` summary lines.
fn verify_button_summary(readme: &str, rows: &[ChecklistRow]) -> Vec<String> {
    let mut errors = Vec::new();
    for (prop, expected) in offered_counts(rows) {
        let needle = format!("| Toggle {prop} | `{prop}` |");
        let found = readme.lines().find(|line| line.trim().starts_with(&needle));
        match found {
            None => errors.push(format!(
                "button summary row for `{prop}` is missing (expected line starting with `{needle}`)"
            )),
            Some(line) => {
                let third = line
                    .trim()
                    .strip_prefix('|')
                    .and_then(|s| s.strip_suffix('|'))
                    .and_then(|s| s.split('|').nth(2))
                    .map(str::trim)
                    .unwrap_or("");
                let actual = third
                    .split_whitespace()
                    .next()
                    .and_then(|tok| tok.parse::<usize>().ok());
                if actual != Some(expected) {
                    errors.push(format!(
                        "button summary for `{prop}` disagrees: on disk `{third}` (count {actual:?}), derived `{expected} components`"
                    ));
                }
            }
        }
    }
    errors
}

/// Updates the `Toggle <prop>` summary counts and the checklist table block.
pub(super) fn update_readme(readme: &str, rows: &[ChecklistRow]) -> Result<String, String> {
    let normalized = readme.replace("\r\n", "\n");
    let counts = offered_counts(rows);
    let mut with_counts = String::with_capacity(normalized.len());
    for line in normalized.split_inclusive('\n') {
        let (content, newline) = match line.strip_suffix('\n') {
            Some(c) => (c, "\n"),
            None => (line, ""),
        };
        let mut replaced = None;
        for (prop, expected) in counts {
            let prefix = format!("| Toggle {prop} | `{prop}` | ");
            if let Some(rest) = content.strip_prefix(&prefix)
                && let Some(end_num) = rest.find(|c: char| !c.is_ascii_digit())
                && end_num > 0
            {
                let tail = &rest[end_num..];
                replaced = Some(format!("{prefix}{expected}{tail}{newline}"));
                break;
            }
        }
        match replaced {
            Some(r) => with_counts.push_str(&r),
            None => with_counts.push_str(line),
        }
    }

    let (prefix, _old_body, suffix) = extract_generated_block(&with_counts)?;
    let table = render_table(rows);
    Ok(format!(
        "{prefix}{BEGIN_MARKER}\n{table}{END_MARKER}{suffix}"
    ))
}

/// Verifies that `readme` on disk matches the catalogue-derived checklist and
/// summary counts, returning detailed cell-level errors when it disagrees.
pub(super) fn verify_readme(readme: &str, rows: &[ChecklistRow]) -> Result<(), Vec<String>> {
    let normalized = readme.replace("\r\n", "\n");
    let mut errors = verify_button_summary(&normalized, rows);

    let (_prefix, body, _suffix) = match extract_generated_block(&normalized) {
        Ok(parts) => parts,
        Err(msg) => {
            errors.push(msg);
            return Err(errors);
        }
    };

    let disk_rows = match parse_disk_rows(body) {
        Ok(parsed) => parsed,
        Err(msg) => {
            errors.push(msg);
            return Err(errors);
        }
    };

    let mut disk_by_component = std::collections::BTreeMap::new();
    for disk in &disk_rows {
        if disk_by_component
            .insert(disk.component.as_str(), disk)
            .is_some()
        {
            errors.push(format!(
                "duplicate row for component `{}` in checklist",
                disk.component
            ));
        }
    }

    for derived in rows {
        match disk_by_component.remove(derived.component.as_str()) {
            None => errors.push(format!(
                "missing row for component `{}` ({})",
                derived.component, derived.class
            )),
            Some(disk) => {
                if disk.class != derived.class {
                    errors.push(format!(
                        "component `{}` class disagrees: on disk `{}`, derived `{}`",
                        derived.component, disk.class, derived.class
                    ));
                }
                for (i, property) in PROPERTIES.iter().enumerate() {
                    let expected = derived.verdict(property).as_markdown();
                    let actual = disk.cells[i].as_str();
                    if actual != expected {
                        errors.push(format!(
                            "component `{}` ({}) property `{property}` disagrees: on disk `{actual}`, derived `{expected}`",
                            derived.component, derived.class
                        ));
                    }
                }
            }
        }
    }

    for (extra, disk) in disk_by_component {
        errors.push(format!(
            "unexpected row for component `{extra}` ({}) not present in `{FORM_REL_PATH}`",
            disk.class
        ));
    }

    // Also catch ordering or formatting drift inside the generated block.
    let expected_table = render_table(rows);
    if errors.is_empty() && body != expected_table {
        errors.push(
            "checklist block formatting or row order disagrees with the generated output"
                .to_string(),
        );
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

#[cfg(test)]
#[path = "test/state_properties_checklist_gate/test.rs"]
mod tests;
