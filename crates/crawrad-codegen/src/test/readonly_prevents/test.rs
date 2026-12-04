//! Guard and coverage for issue #74: `readonly` in the egui target must
//! **prevent** input at the source, never accept a mutation it then reverses
//! or discards.
//!
//! # Principle
//!
//! **Nothing in a readonly path may accept a mutation it then reverses or
//! discards.** Reverse it (`__ro` snapshot-and-restore), discard it (`__ro_copy`
//! / `__ro_text` throwaway mutable buffers), or snap it back — all three accept
//! the input first, and accepting is the defect.
//!
//! Nor may a text control use `.interactive(!readonly)`, which kills focus,
//! selection and `Ctrl+C` on a read-only field: text widgets bind a non-mutable
//! `TextBuffer` (`&mut &str`) and gate `res.changed()` with `!readonly`.

use std::path::Path;

use crate::{Gerador, GeradorRxp};
use crawrad_ir::{Document, Node, Rect};
use crawrad_registry::Registry;

/// Patterns forbidden in any egui component emitter or generated designer:
///
/// 1. `__ro` snapshot-and-restore (`let __ro = ...`, `if let Some(__ro)`).
/// 2. `__ro_copy` / `__ro_target` throwaway mutable string buffers.
/// 3. `__ro_text` throwaway mutable string buffers (SpinEdit).
/// 4. `.interactive(!...readonly)` which destroys selection and copy.
const FORBIDDEN_PATTERNS: &[(&str, &str)] = &[
    ("__ro_copy", "throwaway mutable copy buffer (`__ro_copy`)"),
    ("__ro_text", "throwaway mutable text buffer (`__ro_text`)"),
    (
        "__ro_target",
        "throwaway mutable buffer target (`__ro_target`)",
    ),
    ("let __ro ", "snapshot-and-restore binding (`let __ro`)"),
    ("Some(__ro)", "snapshot-and-restore branch (`Some(__ro)`)"),
    ("= __ro.", "snapshot-and-restore field restore (`= __ro.`)"),
    (
        ".interactive(!",
        "`.interactive(!...)` kills focus, selection and Ctrl+C on readonly text boxes",
    ),
];

/// Scans non-comment lines of `source` for every forbidden readonly shape.
fn forbidden_readonly_shapes(source: &str) -> Vec<String> {
    let mut hits = Vec::new();
    for (idx, line) in source.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        for (needle, reason) in FORBIDDEN_PATTERNS {
            if line.contains(needle) {
                hits.push(format!("line {}: {reason}: `{trimmed}`", idx + 1));
            }
        }
    }
    hits
}

/// Builds a form containing every built-in class that carries `readonly`, plus
/// a second `RadioButton` sibling in the same parent and `on_change` handlers
/// on all controls that support `on_change`.
fn form_with_all_readonly_components(reg: &Registry) -> (Document, Vec<(String, String)>) {
    let mut doc = Document::new("Form1", "Form");
    {
        let form = doc.node_mut("Form1").expect("root form");
        form.set_rect(Rect::new(0.0, 0.0, 900.0, 900.0));
        form.set_name("Form1");
    }

    let mut placed = Vec::new();
    let mut y = 12.0;
    for desc in reg.all() {
        if desc.class == "Form"
            || !desc.supports("egui")
            || !desc.props.iter().any(|p| p.key == "readonly")
        {
            continue;
        }
        let id = reg.suggest_id(desc.class, |i| doc.node(i).is_some());
        let (w, h) = desc.default_size;
        let mut node = reg
            .instantiate(desc.class, id.clone(), Rect::new(12.0, y, w, h))
            .expect("catalogue instantiates readonly control");
        let field = crate::identificador(node.name()).expect("valid identifier");
        if desc.events.iter().any(|e| e.name == "on_change") {
            node.events
                .insert("on_change".to_string(), format!("{field}_change"));
        }
        if desc.events.iter().any(|e| e.name == "on_click") {
            node.events
                .insert("on_click".to_string(), format!("{field}_click"));
        }
        doc.add_child("Form1", node).expect("add child");
        placed.push((desc.class.to_string(), field));
        y += h + 6.0;
    }

    // Add a second RadioButton sibling on the same parent so sibling exclusion
    // and readonly sibling locking are both exercised.
    let mut rb2 = Node::new("radio_button_sibling", "RadioButton");
    rb2.set_name("radio_button_sibling");
    rb2.set_rect(Rect::new(12.0, y, 120.0, 24.0));
    doc.add_child("Form1", rb2).expect("add sibling radio");

    (doc, placed)
}

fn generate_egui_designer(doc: &Document, reg: &Registry) -> String {
    GeradorRxp
        .gerar(doc, "app_ro", reg)
        .expect("egui generation succeeds")
        .into_iter()
        .find(|f| f.caminho.to_string_lossy().ends_with("designer.rs"))
        .expect("designer file")
        .conteudo
}

/// **Guard**: nothing in a readonly path may accept a mutation it then reverses
/// or discards. Scans every egui component emitter source file AND the
/// generated designer for every built-in `readonly` class plus inheriting
/// `PriceEdit`.
#[test]
fn readonly_path_never_accepts_a_mutation_to_reverse_or_discard_in_egui_emitters() {
    let emitters_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("targets")
        .join("egui")
        .join("components");

    let mut source_hits = Vec::new();
    let mut scanned = 0usize;
    for entry in std::fs::read_dir(&emitters_dir).expect("read egui components dir") {
        let path = entry.expect("dir entry").path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        scanned += 1;
        let content = std::fs::read_to_string(&path).expect("read emitter source");
        for hit in forbidden_readonly_shapes(&content) {
            source_hits.push(format!("{}: {hit}", path.display()));
        }
    }
    assert!(
        scanned >= 40,
        "guard scanned only {scanned} emitter files under {} — check the path",
        emitters_dir.display()
    );
    assert!(
        source_hits.is_empty(),
        "forbidden readonly reverse/discard shape found in egui emitters \
         (nothing in a readonly path may accept a mutation it then reverses or discards):\n  {}",
        source_hits.join("\n  ")
    );

    let mut reg = Registry::builtin();
    reg.register_external(crawrad_registry::sample_price_edit())
        .expect("PriceEdit registers");
    let (doc, placed) = form_with_all_readonly_components(&reg);

    assert!(
        placed.len() >= 17,
        "expected at least 16 built-in readonly classes + PriceEdit, found {}: {placed:?}",
        placed.len()
    );

    let designer = generate_egui_designer(&doc, &reg);
    let emitted_hits = forbidden_readonly_shapes(&designer);
    assert!(
        emitted_hits.is_empty(),
        "forbidden readonly reverse/discard shape found in generated egui designer:\n  {}",
        emitted_hits.join("\n  ")
    );
}

/// **The guard bites**: feed all three forbidden shapes (plus `.interactive(!...)`)
/// that shipped previously and verify the guard catches every single one.
#[test]
fn the_guard_catches_all_three_forbidden_readonly_shapes() {
    let snapshot_and_restore = "\
        let __ro = if self.spin_edit1.readonly { Some(self.spin_edit1.clone()) } else { None };\n\
        if let Some(__ro) = __ro {\n\
            self.spin_edit1.value = __ro.value;\n\
        }\n";
    assert!(
        !forbidden_readonly_shapes(snapshot_and_restore).is_empty(),
        "guard must catch __ro snapshot-and-restore"
    );

    let throwaway_copy = "\
        let mut __ro_copy = self.edit1.text.clone();\n\
        let __ro_target = if self.edit1.readonly { &mut __ro_copy } else { &mut self.edit1.text };\n";
    assert!(
        !forbidden_readonly_shapes(throwaway_copy).is_empty(),
        "guard must catch __ro_copy throwaway buffer"
    );

    let throwaway_text = "\
        let mut __ro_text = self.spin_edit1.value.to_string();\n\
        ui.put(field, egui::TextEdit::singleline(&mut __ro_text));\n";
    assert!(
        !forbidden_readonly_shapes(throwaway_text).is_empty(),
        "guard must catch __ro_text throwaway buffer"
    );

    let kills_copy = "\
        egui::TextEdit::singleline(&mut self.edit1.text).interactive(!self.edit1.readonly)\n";
    assert!(
        !forbidden_readonly_shapes(kills_copy).is_empty(),
        "guard must catch .interactive(!readonly)"
    );
}

/// **Positive coverage**: every built-in `readonly` component (all 16) plus an
/// inheriting `SpinEdit` (`PriceEdit`) emits the prevent-the-input shape.
#[test]
fn every_egui_readonly_component_prevents_input_at_source() {
    let mut reg = Registry::builtin();
    reg.register_external(crawrad_registry::sample_price_edit())
        .expect("PriceEdit registers");
    let (doc, placed) = form_with_all_readonly_components(&reg);

    let designer = generate_egui_designer(&doc, &reg);

    let field_of = |class: &str| -> String {
        placed
            .iter()
            .find(|(c, _)| c == class)
            .map(|(_, f)| f.clone())
            .unwrap_or_else(|| panic!("missing class {class} in {placed:?}"))
    };

    // 1. Edit: &mut &str non-mutable TextBuffer + res.changed() gated with !readonly
    let edt = field_of("Edit");
    assert!(designer.contains(&format!("text_view = self.{edt}.text.as_str();")));
    assert!(designer.contains(&format!(
        "if res.changed() && !self.{edt}.readonly && self.{edt}.numbers_only"
    )));
    assert!(designer.contains(&format!(
        "if res.changed() && !self.{edt}.readonly {{\n                self.{edt}_change();"
    )));

    // 2. MaskEdit: &mut &str + mask reshape and on_change gated with !readonly
    let msk = field_of("MaskEdit");
    assert!(designer.contains(&format!("text_view = self.{msk}.text.as_str();")));
    assert!(designer.contains(&format!(
        "if res.changed() && !self.{msk}.readonly {{\n                hold_text("
    )));
    assert!(designer.contains(&format!(
        "if res.changed() && !self.{msk}.readonly {{\n                self.{msk}_change();"
    )));

    // 3. Memo: &mut &str + .changed() gated with !readonly
    let mmo = field_of("Memo");
    assert!(designer.contains(&format!("text_view = self.{mmo}.text.as_str();")));
    assert!(designer.contains(&format!(").changed() && !self.{mmo}.readonly {{")));

    // 4. SpinEdit (plain): &mut &str + step buttons gated with !readonly
    let spn = field_of("SpinEdit");
    assert!(designer.contains(&format!(
        "if self.{spn}.readonly {{\n                        ui.data_mut(|d| d.remove::<String>(edit_id));\n                        let display = self.{spn}.value.to_string();\n                        let mut text_view = display.as_str();"
    )));
    assert!(designer.contains(&format!("if up_resp.clicked() && !self.{spn}.readonly")));
    assert!(designer.contains(&format!("if down_resp.clicked() && !self.{spn}.readonly")));

    // 4b. SpinEdit (inheriting — PriceEdit): readonly branch uses &mut &str with ext.display
    let ped = field_of("PriceEdit");
    assert!(designer.contains(&format!(
        "if self.{ped}.readonly {{\n                        ui.data_mut(|d| d.remove::<String>(edit_id));\n                        let display = self.{ped}_ext.display(self.{ped}.value);\n                        let mut text_view = display.as_str();"
    )));

    // 5. DateTimePicker: &mut &str + ArrowUp/ArrowDown and res.changed() gated with !readonly
    let dtp = field_of("DateTimePicker");
    assert!(designer.contains(&format!("text_view = self.{dtp}.shown.as_str();")));
    assert!(designer.contains(&format!("if res.has_focus() && !self.{dtp}.readonly")));
    assert!(designer.contains(&format!("if res.changed() && !self.{dtp}.readonly")));

    // 6. ComboBox: &mut &str + DropDown and DropDownList selection gated with !readonly
    let cbo = field_of("ComboBox");
    assert!(designer.contains(&format!("text_view = self.{cbo}.text.as_str();")));
    assert!(designer.contains(&format!("if text_res.changed() && !self.{cbo}.readonly")));
    assert!(designer.contains(&format!(
        "if self.{cbo}.readonly {{\n                                        close_popup = true;"
    )));
    assert!(designer.contains(&format!("&& !self.{cbo}.readonly")));
    assert!(!designer.contains(&format!(
        ".selectable_value(\n                                    &mut self.{cbo}.selected"
    )));

    // 7. Grid: clears open editor on readonly + refuses double-click opening editor
    let grd = field_of("Grid");
    assert!(designer.contains(&format!(
        "if self.{grd}.readonly {{\n                self.{grd}.editor = None;"
    )));
    assert!(designer.contains(&format!(
        "if self.{grd}.editing && !self.{grd}.readonly && response.double_clicked()"
    )));

    // 8. RadioButton: refuses click when self or checked sibling is readonly
    let rdo = field_of("RadioButton");
    assert!(designer.contains(&format!(
        "if clicked && !self.{rdo}.readonly && !(self.radio_button_sibling.checked && self.radio_button_sibling.readonly)"
    )));
    assert!(designer.contains(&format!(
        "if clicked && !self.radio_button_sibling.readonly && !(self.{rdo}.checked && self.{rdo}.readonly)"
    )));

    // 9. RadioGroup: click gated with !readonly
    let rgp = field_of("RadioGroup");
    assert!(designer.contains(&format!(".clicked() && !self.{rgp}.readonly")));

    // 10. Toggle: click gated with !readonly
    let tgl = field_of("Toggle");
    assert!(designer.contains(&format!("if resp.clicked() && !self.{tgl}.readonly")));

    // 11. Chips: interaction block gated with !readonly
    let chp = field_of("Chips");
    assert!(designer.contains(&format!("if self.{chp}.enabled && !self.{chp}.readonly")));

    // 12. ColorBox: row click gated with !readonly
    let clr = field_of("ColorBox");
    assert!(designer.contains(&format!("if row.clicked() && !self.{clr}.readonly")));

    // 13. CheckBox: readonly_checkbox + caption click gated with !readonly
    let chk = field_of("CheckBox");
    assert!(designer.contains(&format!(
        "readonly_checkbox(ui, self.{chk}.checked, self.{chk}.state == \"cbGrayed\", self.{chk}.text.as_str())"
    )));
    assert!(designer.contains(&format!("if !self.{chk}.readonly && caption.clicked()")));

    // 14. CheckListBox: readonly_checkbox when readonly
    let clb = field_of("CheckListBox");
    assert!(designer.contains(&format!(
        "if self.{clb}.readonly {{\n                                    readonly_checkbox(ui, checked, false, text.as_str());"
    )));

    // 15. MultiSelect: readonly_checkbox when readonly
    let msl = field_of("MultiSelect");
    assert!(designer.contains(&format!(
        "if self.{msl}.readonly {{\n                            readonly_checkbox(ui, checked, false, text.as_str());"
    )));

    // 16. TrackBar: readonly_track_bar + PageUp/PageDown and on_change gated with !readonly
    let tb = field_of("TrackBar");
    assert!(designer.contains(&format!(
        "if self.{tb}.readonly {{\n                    readonly_track_bar(ui, r, self.{tb}.position, lo, hi, vertical)"
    )));
    assert!(designer.contains(&format!("if resp.has_focus() && !self.{tb}.readonly")));
    assert!(designer.contains(&format!("if resp.changed() && !self.{tb}.readonly")));
}
