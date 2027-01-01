use super::*;

#[test]
fn an_ellipsis_action_is_refused_only_while_a_dialog_is_open() {
    assert!(modal_refusal(true, "Options...").is_some());
    assert!(modal_refusal(true, "New Project\u{2026}").is_some());
    assert!(modal_refusal(true, "Undo").is_none());
    assert!(modal_refusal(false, "Options...").is_none());
}

#[test]
fn esc_presses_cancel_or_else_close() {
    assert_eq!(OPTIONS.cancel_control(), Some("opt_cancel"));
    assert_eq!(BUILD.cancel_control(), Some("bld_close"));
    assert_eq!(NEW_PROJECT.cancel_control(), Some("np_cancel"));
}

/// A dialog absent from `veil_roots` is not modal: `modal_open` answers "no
/// dialog", key dispatch hands the keystroke to the window behind, and typing
/// in the dialog lands in the user's source file. That happened to the Note
/// dialog, so every dialog that owns a veil is named here.
#[test]
fn a_dialog_with_a_veil_is_modal() {
    let roots: Vec<_> = veil_roots().collect();
    for veil in ["note_dialog", "shrink_dialog", "environment_dialog"] {
        assert!(roots.contains(&veil), "{veil} owns a veil but is not modal");
    }
}

#[test]
fn every_veil_is_named_once() {
    let roots: Vec<_> = veil_roots().collect();
    assert!(roots.contains(&"shrink_dialog") && roots.contains(&"goto_dialog"));
    let unique: std::collections::BTreeSet<_> = roots.iter().collect();
    assert_eq!(unique.len(), roots.len());
}

fn find(name: &str) -> Option<Control> {
    NEW_PROJECT.expanded().into_iter().find(|c| c.name == name)
}

#[test]
fn a_repeated_row_expands_with_its_label() {
    assert_eq!(
        find("np_cat_list").map(|c| c.kind),
        Some(ControlKind::Label)
    );
    assert_eq!(
        find("np_card_7").and_then(|c| c.text_of).as_deref(),
        Some("np_c7_title")
    );
    assert_eq!(find("np_c3_fav").map(|c| c.kind), Some(ControlKind::Button));
    assert_eq!(
        find("np_escolher").map(|c| c.kind),
        Some(ControlKind::Button)
    );
    let all = NEW_PROJECT.expanded();
    assert_eq!(
        all.iter().filter(|c| c.name.starts_with("np_cat_")).count(),
        1
    );
    assert_eq!(
        all.iter()
            .filter(|c| c.name.starts_with("np_card_"))
            .count(),
        12
    );
    assert!(
        !all.iter().any(|c| c.name.contains("{i}")),
        "every {{i}} is expanded"
    );
}

/// Every control the table names must exist in the dialog's DSL: a misspelt
/// name would read as an empty control, silently.
#[test]
fn every_new_project_control_exists_in_the_dialog_dsl() {
    let dsl = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../crawrad-ide/src/ide_app/dialogs/dsl/project_dialogs.rs"
    ))
    .expect("the New Project DSL");
    for c in NEW_PROJECT.expanded() {
        assert!(
            dsl.contains(&format!("{} = <", c.name)),
            "{} is not in the New Project DSL",
            c.name
        );
        if let Some(label) = c.text_of {
            assert!(
                dsl.contains(&format!("{label} = <")),
                "{label} is not in the New Project DSL"
            );
        }
    }
}

/// The screen says which tool is missing and installs it by the button of its row:
/// an agent read no row at all, and could only install everything (#522).
#[test]
fn every_row_of_the_environment_check_is_told_with_its_button() {
    let dsl = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../makepad-code-editor/src/environment_view.rs"
    ))
    .expect("the Environment Check");
    let controls = crate::dialogs::ENVIRONMENT.expanded();
    for part in controls.iter().flat_map(|c| c.name.split('.')) {
        assert!(
            dsl.contains(&format!("{part} = <")),
            "{part} is not in the screen"
        );
    }
    let rows = dsl.matches("= <EnvToolRow>").count();
    let buttons = controls.iter().filter(|c| c.name.ends_with(".btn"));
    assert_eq!(buttons.count(), rows, "one per row");
}

#[test]
fn every_build_control_exists_in_the_dialog_dsl() {
    let dsl = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../crawrad-ide/src/ide_app/dialogs/dsl/tools_dialogs.rs"
    ))
    .expect("the Build DSL");
    for c in BUILD.expanded().into_iter() {
        assert!(
            dsl.contains(&format!("{} = <", c.name)),
            "{} is not in the Build DSL",
            c.name
        );
        if let Some(label) = c.text_of {
            assert!(
                dsl.contains(&format!("{label} = <")),
                "{label} is not in the Build DSL"
            );
        }
    }
}

#[test]
fn every_options_control_exists_in_the_dialog_dsl() {
    let dsl = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../crawrad-ide/src/ide_app/dialogs/dsl/options_dialog.rs"
    ))
    .expect("the Options DSL");
    let all = OPTIONS.expanded();
    assert!(
        all.len() > 50,
        "the Options table lists its controls ({})",
        all.len()
    );
    for c in all {
        assert!(
            dsl.contains(&format!("{} = <", c.name)),
            "{} is not in the Options DSL",
            c.name
        );
    }
}

/// The kind a widget type is read as — the same mapping as `tools/gen_dialog_table.py`.
fn kind_of(ty: &str) -> Option<ControlKind> {
    let text = [
        "CrawradCampoDenso",
        "CrawradPropInput",
        "CrawradTextInput",
        "CrawradLinesText",
        "TextInput",
    ];
    let label = [
        "CrawradDialogTitle",
        "CrawradLabel",
        "CrawradLabelMuted",
        "CrawradMonoLabel",
        "CrawradMonoLabelMuted",
        "Label",
    ];
    match ty {
        // A widget that IS a dialog's body is not a control in it:
        // `EnvironmentCheckView` is not a check box named `view`.
        // ...except the combo, which IS a control: a field and a list,
        // because Makepad's drop-down never opens its menu here.
        "ComboView" => Some(ControlKind::Drop),
        t if t.ends_with("View") => None,
        "CrawradItemsRow" => Some(ControlKind::Row),
        t if t.contains("Button") || t.contains("Radio") => Some(ControlKind::Button),
        t if t.contains("Check") => Some(ControlKind::Check),
        // The house combo IS a drop-down to whoever drives it: Makepad's
        // never opens its menu here, so the control is a button and a
        // list, and `dialog.set_field` names an item exactly the same.
        t if t.contains("Drop") || t == "ComboView" => Some(ControlKind::Drop),
        t if text.contains(&t) || t.contains("Input") => Some(ControlKind::Text),
        t if label.contains(&t) => Some(ControlKind::Label),
        _ => None,
    }
}

/// `name = <Type` pairs in a piece of DSL, in order.
fn declared(block: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in block.lines() {
        let mut rest = line;
        while let Some(at) = rest.find(" = <") {
            let name: String = rest[..at]
                .chars()
                .rev()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            let after = &rest[at + 4..];
            let ty: String = after
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect();
            if name.starts_with(|c: char| c.is_ascii_lowercase()) {
                out.push((name, ty));
            }
            rest = after;
        }
    }
    out
}

/// **Every `pub Name = ... { ... }` in the widget crate**, by name.
///
/// A dialog whose body is a widget from another crate names it and stops:
/// the shell's DSL says `view = <ModelEffortView> {}` and nothing more. Read
/// that way, `about` and `model_effort` had NO controls, so an agent saw the
/// dialog open and could not press OK in it. Measured on 10/12/2026 by
/// opening the dialog in a live IDE and asking `view.get_dialog`.
fn widget_blocks() -> std::collections::BTreeMap<String, String> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../makepad-code-editor/src");
    let mut out = std::collections::BTreeMap::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let Ok(text) = std::fs::read_to_string(entry.path()) else {
            continue;
        };
        let mut from = 0;
        while let Some(at) = text[from..].find("\n    pub ") {
            let head = from + at + "\n    pub ".len();
            let name: String = text[head..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect();
            from = head + name.len().max(1);
            if name.is_empty() || !name.starts_with(|c: char| c.is_ascii_uppercase()) {
                continue;
            }
            if !text[head + name.len()..].starts_with(" = ") {
                continue;
            }
            let Some(body) = body_after(&text, head + name.len()) else {
                continue;
            };
            out.insert(name, body);
        }
    }
    out
}

/// The brace-matched body that follows, skipping Makepad's `{{Type}}` marker.
fn body_after(text: &str, from: usize) -> Option<String> {
    let mut at = from + text[from..].find('{')?;
    if text[at..].starts_with("{{") {
        let close = at + text[at..].find("}}")? + 2;
        at = close + text[close..].find('{')?;
    }
    let mut depth = 0usize;
    for (i, c) in text[at..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(text[at..at + i + 1].to_string());
                }
            }
            _ => {}
        }
    }
    None
}

const LIST: &str = " = <PortalList> {";

/// The block with the inside of each list taken out: what a row has is in `LISTS`.
fn without_lists(block: &str) -> String {
    let mut out = block.to_string();
    let mut from = 0;
    while let Some(at) = out[from..].find(LIST) {
        let brace = from + at + LIST.len() - 1;
        let inside = body_after(&out, brace).expect("a list that closes").len();
        out.replace_range(brace..brace + inside, "{}");
        from = brace;
    }
    out
}

/// A list of a dialog that is not in the table is a list an agent cannot read: fifteen of
/// them came out empty, the recovery dialog's among them.
#[test]
fn every_list_of_a_dialog_is_in_the_table_and_its_parts_exist() {
    let shell = concat!(env!("CARGO_MANIFEST_DIR"), "/../crawrad-ide/src/ide_app");
    let read = |folder: &str| -> String {
        let files = std::fs::read_dir(format!("{shell}/{folder}")).expect("the shell's DSL");
        let texts = files.filter_map(|e| std::fs::read_to_string(e.ok()?.path()).ok());
        texts.collect()
    };
    let mut dialogs = read("dialogs/dsl");
    // And the lists inside the widgets that some dialogs are made of.
    let widgets = concat!(env!("CARGO_MANIFEST_DIR"), "/../makepad-code-editor/src");
    for file in std::fs::read_dir(widgets).expect("the widgets") {
        let text = std::fs::read_to_string(file.expect("a file").path()).unwrap_or_default();
        let made_of = |view: &str| dialogs.contains(&format!("<{view}>"));
        let mut views = text.split("pub struct ").skip(1);
        let mut views = views.by_ref().filter_map(|s| s.split_whitespace().next());
        if views.any(|view| view.ends_with("View") && made_of(view)) {
            dialogs += &text;
        }
    }
    let mut drawn: Vec<&str> = dialogs
        .match_indices(LIST)
        .map(|(at, _)| {
            dialogs[..at]
                .rsplit(char::is_whitespace)
                .next()
                .expect("a name")
        })
        // Its rows are only painted: there is no control in them to read or press.
        .filter(|name| *name != "bld_size_list")
        .collect();
    let lists = crate::dialogs_table::LISTS;
    let mut told: Vec<&str> = lists.iter().map(|l| l.name).collect();
    drawn.sort_unstable();
    told.sort_unstable();
    assert_eq!(told, drawn, "run tools/gen_dialog_table.py");
    let everything = dialogs + &read("theme");
    for list in lists {
        assert!(
            all().iter().any(|d| d.root[0] == list.root),
            "no dialog {}",
            list.root
        );
        assert!(!list.controls.is_empty(), "{} says nothing", list.name);
        for part in list.controls.iter().flat_map(|c| c.name.split('.')) {
            assert!(
                everything.contains(&format!("{part} = <")),
                "{}: {part} is not in the DSL",
                list.name
            );
        }
    }
}

#[test]
fn a_row_is_told_by_what_it_shows_and_what_can_be_done_in_it() {
    let recover = crate::dialogs_table::RECOVER;
    let shown = |text: &str| ControlState {
        text: text.into(),
        rect: [0.0, 0.0, 90.0, 20.0],
        visible: true,
        checked: None,
        items: Vec::new(),
    };
    let on_screen = |list: &str| match list {
        "rec_list" => vec![(3, [1.0, 2.0, 500.0, 20.0])],
        _ => Vec::new(),
    };
    let told = describe(&recover, &[], on_screen, |c| match c.name.as_str() {
        "rec_list.3.file" => shown("src/main.rs"),
        "rec_list.3.copy" => shown("10:41"),
        "rec_list.3.marca" => ControlState {
            checked: Some(true),
            ..shown("")
        },
        // Made for the row and not drawn in it
        "rec_list.3.disk" => ControlState {
            rect: [0.0; 4],
            ..shown("from before")
        },
        _ => ControlState::default(),
    });
    assert_eq!(
        told["rows"],
        serde_json::json!([{"text": "src/main.rs | 10:41", "rect": [1.0, 2.0, 500.0, 20.0]}])
    );
    let controls = told["controls"].as_array().expect("controls");
    let mark = controls.last().expect("the check box of the row");
    assert_eq!(mark["name"], "rec_list.3.marca");
    assert_eq!(mark["text"], "src/main.rs | 10:41");
    assert_eq!(mark["checked"], true);
    assert!(controls.iter().all(|c| c["name"] != "rec_list.3.file"));
}

/// A grid has several in one row: each says its own, not what is beside it.
#[test]
fn a_cell_of_a_grid_says_only_its_own() {
    let images = crate::dialogs_table::IMAGELIST;
    let told = describe(
        &images,
        &[],
        |_| vec![(0, [0.0, 0.0, 9.0, 9.0])],
        |c| ControlState {
            text: match c.name.as_str() {
                "iml_grid.0.c0.cel_indice" => "0".into(),
                "iml_grid.0.c1.cel_indice" => "1".into(),
                _ => String::new(),
            },
            rect: [0.0, 0.0, 9.0, 9.0],
            visible: true,
            ..ControlState::default()
        },
    );
    let controls = told["controls"].as_array().expect("controls");
    let cell = controls.iter().find(|c| c["name"] == "iml_grid.0.c1.alvo");
    assert_eq!(cell.expect("the second cell")["text"], "1");
}

/// Follows every `<SomeWidget>` in `block` into the crate that defines it.
fn reach_into_widgets(
    block: &str,
    blocks: &std::collections::BTreeMap<String, String>,
    seen: &mut Vec<String>,
    want: &mut Vec<(String, ControlKind)>,
) {
    let mut rest = block;
    while let Some(at) = rest.find('<') {
        let after = &rest[at + 1..];
        let ty: String = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();
        rest = after;
        if ty.is_empty() || seen.contains(&ty) {
            continue;
        }
        let Some(inner) = blocks.get(&ty) else {
            continue;
        };
        seen.push(ty);
        for (name, inner_ty) in declared(inner) {
            if let Some(k) = kind_of(&inner_ty).filter(|_| name != "dlg")
                && !want.iter().any(|(n, _)| *n == name)
            {
                want.push((name, k));
            }
        }
        reach_into_widgets(&inner.clone(), blocks, seen, want);
    }
}

/// The generated table and the DSL agree in BOTH directions: every control the
/// table names is in its dialog, and every control the dialog declares is in the
/// table. A drift means `python tools/gen_dialog_table.py` was not run.
#[test]
fn every_generated_dialog_matches_its_dsl() {
    let shell = concat!(env!("CARGO_MANIFEST_DIR"), "/../crawrad-ide/src/ide_app");
    let main = std::fs::read_to_string(format!("{shell}/dsl_main.rs")).expect("dsl_main.rs");
    let dir = format!("{shell}/dialogs/dsl");
    let sources: Vec<String> = std::fs::read_dir(&dir)
        .expect("the dialogs' DSL")
        .filter_map(|e| std::fs::read_to_string(e.ok()?.path()).ok())
        .collect();
    let blocks = widget_blocks();
    for spec in crate::dialogs_table::GENERATED {
        let instance = format!("{} = <", spec.root[0]);
        let at = main
            .find(&instance)
            .unwrap_or_else(|| panic!("{} is not in dsl_main.rs", spec.root[0]));
        let template: String = main[at + instance.len()..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();
        let head = format!("pub {template} = ");
        let text = sources
            .iter()
            .find(|s| s.contains(&head))
            .unwrap_or_else(|| panic!("{template} is not in the dialogs' DSL"));
        let start = text.find(&head).expect("found above");
        let end = text[start + 1..]
            .find("pub Crawrad")
            .map_or(text.len(), |e| start + 1 + e);
        let block = without_lists(&text[start..end]);
        let mut want: Vec<(String, ControlKind)> = Vec::new();
        for (name, ty) in declared(&block) {
            if let Some(k) = kind_of(&ty).filter(|_| name != "dlg")
                && !want.iter().any(|(n, _)| *n == name)
            {
                want.push((name, k));
            }
        }
        reach_into_widgets(&block, &blocks, &mut Vec::new(), &mut want);
        let have: Vec<(String, ControlKind)> = spec
            .expanded()
            .into_iter()
            .map(|c| (c.name, c.kind))
            .collect();
        assert_eq!(
            have, want,
            "{}: the generated table and its DSL differ — run tools/gen_dialog_table.py",
            spec.name
        );
    }
}

#[test]
fn every_dialog_has_a_distinct_root() {
    let roots: Vec<_> = all().iter().map(|d| d.root[0]).collect();
    let mut unique = roots.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(
        roots.len(),
        unique.len(),
        "two dialogs share a root: {roots:?}"
    );
    // Thirty since #198, which brought in the four the DSL had and the
    // table did not: `platform`, `build_run`, `environment` and
    // `acp_diagnostic`. Thirty-one since #251 added `about`, thirty-two
    // since #252 added `model_effort`, and thirty-one again once `mcp`
    // went: nothing could open it. A dialog an agent cannot read is a
    // dialog it cannot press a button in, which is why this number is
    // written down rather than counted. Thirty-two since #303 added
    // `save_template`, thirty-three since the Explorer's `name` dialog
    // (New File, New Folder, Rename and Delete ask in it), thirty-four
    // since Clone Repository (#350), thirty-five since Demos (#610).
    assert_eq!(roots.len(), 35);
}

/// **Every dialog the shell declares has a row in the table.**
///
/// The gate beside this one walks the TABLE and checks each entry against
/// the DSL. A dialog that is in the DSL and missing from the table is never
/// visited by it, so the drift is invisible: that is how `platform`,
/// `build_run`, `environment` and `acp_diagnostic` stayed unreadable while
/// the gate stayed green (#198). The platform picker is the one that hurt --
/// it is the first thing a multi-platform project asks, and an agent
/// driving the IDE walked into it blind.
///
/// This asks the other direction. A dialog may be left out only with its
/// name written here and the reason beside it.
#[test]
fn every_dialog_in_the_dsl_has_a_row_in_the_table() {
    let shell = concat!(env!("CARGO_MANIFEST_DIR"), "/../crawrad-ide/src/ide_app");
    let main = std::fs::read_to_string(format!("{shell}/dsl_main.rs")).expect("dsl_main.rs");

    // Named here, and not anywhere else, because the reason is the point.
    let excused: &[(&str, &str)] = &[
        (
            "shrink_dialog",
            "a veil and nothing else: it has no controls to press",
        ),
        (
            "note_dialog",
            "the Notes side panel's own editor, described by hand in `dialogs.rs`",
        ),
    ];

    let described: Vec<&str> = crate::dialogs::all().iter().map(|d| d.root[0]).collect();
    let mut missing = Vec::new();
    for line in main.lines() {
        let Some(at) = line.find("_dialog = <") else {
            continue;
        };
        let name: String = line[..at + "_dialog".len()]
            .chars()
            .rev()
            .take_while(|c| c.is_ascii_lowercase() || *c == '_' || c.is_ascii_digit())
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        if name.is_empty() || !line[at..].contains("Dialog>") {
            continue;
        }
        if described.contains(&name.as_str()) || excused.iter().any(|(n, _)| *n == name) {
            continue;
        }
        missing.push(name);
    }
    missing.sort();
    missing.dedup();
    assert!(
        missing.is_empty(),
        "the shell has dialogs the table cannot read, so `view.get_dialog` is \
         blind to them and an agent cannot press a button in one: {missing:?}. \
         Run `python tools/gen_dialog_table.py`, or excuse each with its reason."
    );
}
