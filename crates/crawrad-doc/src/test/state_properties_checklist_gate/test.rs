//! Tests for the state-properties checklist gate (issue #65).

use std::collections::BTreeSet;

use crawrad_ir::Document;
use crawrad_registry::Registry;

use super::{
    BLESS_ENV, ENABLED_INERT, FORM_REL_PATH, HOLDS_USER_VALUE, README_REL_PATH, Verdict,
    derive_rows, derive_verdict, offered_counts, render_table, update_readme, verify_readme,
    workspace_root,
};

/// Minimum number of subject components expected on the example form, so the
/// gate fails loudly if the form path or loader ever yields an empty sweep.
const MIN_MEASURED_COMPONENTS: usize = 40;

#[test]
fn the_state_properties_checklist_matches_the_catalogue() {
    let root = workspace_root();
    let form_path = root.join(FORM_REL_PATH);
    let readme_path = root.join(README_REL_PATH);

    let doc = Document::load(&form_path)
        .unwrap_or_else(|e| panic!("failed to load `{}`: {e}", form_path.display()));
    let registry = Registry::builtin();
    let rows = derive_rows(&doc, &registry).expect("all form classes exist in the catalogue");

    assert!(
        rows.len() >= MIN_MEASURED_COMPONENTS,
        "measured only {} component(s) in `{FORM_REL_PATH}`, expected at least \
         {MIN_MEASURED_COMPONENTS} — the gate must not go green on an empty sweep",
        rows.len()
    );

    let readme = std::fs::read_to_string(&readme_path)
        .unwrap_or_else(|e| panic!("failed to read `{}`: {e}", readme_path.display()));

    if std::env::var_os(BLESS_ENV).is_some() {
        let updated = update_readme(&readme, &rows)
            .unwrap_or_else(|e| panic!("failed to bless `{README_REL_PATH}`: {e}"));
        std::fs::write(&readme_path, updated)
            .unwrap_or_else(|e| panic!("failed to write `{}`: {e}", readme_path.display()));
        return;
    }

    if let Err(errors) = verify_readme(&readme, &rows) {
        panic!(
            "`{README_REL_PATH}` disagrees with the catalogue and judgement lists:\n  - {}\n\n\
             If the catalogue, form, or judgement lists changed on purpose, re-record with:\n\
             `{BLESS_ENV}=1 cargo test -p crawrad-doc state_properties_checklist`",
            errors.join("\n  - ")
        );
    }
}

#[test]
fn judgement_lists_are_sorted_unique_disjoint_and_valid_classes() {
    let registry = Registry::builtin();

    for (label, list) in [
        ("HOLDS_USER_VALUE", HOLDS_USER_VALUE),
        ("ENABLED_INERT", ENABLED_INERT),
    ] {
        assert!(!list.is_empty(), "{label} must not be empty");
        for pair in list.windows(2) {
            assert!(
                pair[0] < pair[1],
                "{label} must be strictly sorted and duplicate-free: `{}` before `{}`",
                pair[0],
                pair[1]
            );
        }
        for class in list {
            assert!(
                registry.get(class).is_some(),
                "{label} names `{class}`, which does not exist in `Registry::builtin()`"
            );
        }
    }

    let value_set: BTreeSet<&str> = HOLDS_USER_VALUE.iter().copied().collect();
    let inert_set: BTreeSet<&str> = ENABLED_INERT.iter().copied().collect();
    let overlap: Vec<&&str> = value_set.intersection(&inert_set).collect();
    assert!(
        overlap.is_empty(),
        "a class that holds a user-editable value cannot be visually inert: {overlap:?}"
    );
}

#[test]
fn verdict_derivation_covers_all_five_verdicts() {
    let registry = Registry::builtin();

    // Must: Edit carries enabled, visible, readonly and holds a user value.
    let edit = registry.get("Edit").expect("Edit in catalogue");
    assert_eq!(derive_verdict(edit, "enabled"), Verdict::Must);
    assert_eq!(derive_verdict(edit, "visible"), Verdict::Must);
    assert_eq!(derive_verdict(edit, "readonly"), Verdict::Must);

    // NotApplicable: Button does not hold a user value and does not offer readonly.
    let button = registry.get("Button").expect("Button in catalogue");
    assert_eq!(derive_verdict(button, "readonly"), Verdict::NotApplicable);

    // NotApplicable on visible: Timer is non-visual and does not offer visible.
    let timer = registry.get("Timer").expect("Timer in catalogue");
    assert_eq!(derive_verdict(timer, "enabled"), Verdict::Must);
    assert_eq!(derive_verdict(timer, "visible"), Verdict::NotApplicable);

    // Inert: Bevel is in ENABLED_INERT and offers enabled.
    let bevel = registry.get("Bevel").expect("Bevel in catalogue");
    assert_eq!(derive_verdict(bevel, "enabled"), Verdict::Inert);

    // GAP: a class in HOLDS_USER_VALUE whose readonly prop was stripped.
    let mut stripped_edit = edit.clone();
    stripped_edit.props.retain(|p| p.key != "readonly");
    assert_eq!(derive_verdict(&stripped_edit, "readonly"), Verdict::Gap);

    // Noise: a class NOT in HOLDS_USER_VALUE that was given Props::readonly.
    let mut noisy_button = button.clone();
    noisy_button
        .props
        .push(crawrad_registry::Props::readonly(false));
    assert_eq!(derive_verdict(&noisy_button, "readonly"), Verdict::Noise);

    // Noise on visible: a non-visual class that was given Props::visible.
    let mut noisy_timer = timer.clone();
    noisy_timer
        .props
        .push(crawrad_registry::Props::visible(true));
    assert_eq!(derive_verdict(&noisy_timer, "visible"), Verdict::Noise);
}

#[test]
fn mutation_proof_wrong_cell_names_component_and_property() {
    let root = workspace_root();
    let doc = Document::load(root.join(FORM_REL_PATH)).expect("load form");
    let registry = Registry::builtin();
    let rows = derive_rows(&doc, &registry).expect("derive rows");

    let sample = format!(
        "Intro prose.\n\n\
         | button | flips | on |\n\
         |---|---|---|\n\
         | Toggle enabled | `enabled` | {} components |\n\
         | Toggle visible | `visible` | {} components — every one but the Timer |\n\
         | Toggle readonly | `readonly` | {} components |\n\n\
         {}\n{}\
         {}\n\n\
         Trailing prose.\n",
        offered_counts(&rows)[0].1,
        offered_counts(&rows)[1].1,
        offered_counts(&rows)[2].1,
        super::BEGIN_MARKER,
        render_table(&rows),
        super::END_MARKER,
    );

    assert!(verify_readme(&sample, &rows).is_ok());

    let mutated = sample.replacen(
        "| `edit1` | Edit | **must** | **must** | **must** |",
        "| `edit1` | Edit | **must** | **must** | `GAP` |",
        1,
    );
    assert_ne!(sample, mutated, "mutation must actually change a cell");

    let errors = verify_readme(&mutated, &rows).expect_err("mutated cell must fail");
    assert!(
        errors
            .iter()
            .any(|msg| msg.contains("edit1") && msg.contains("readonly")),
        "expected failure naming `edit1` and `readonly`, got: {errors:?}"
    );
}

#[test]
fn mutation_proof_wrong_button_summary_count_is_caught_and_blessed() {
    let root = workspace_root();
    let doc = Document::load(root.join(FORM_REL_PATH)).expect("load form");
    let registry = Registry::builtin();
    let rows = derive_rows(&doc, &registry).expect("derive rows");

    let counts = offered_counts(&rows);
    let sample = format!(
        "Intro prose.\n\n\
         | button | flips | on |\n\
         |---|---|---|\n\
         | Toggle enabled | `enabled` | {} components |\n\
         | Toggle visible | `visible` | {} components — every one but the Timer |\n\
         | Toggle readonly | `readonly` | 3 components |\n\n\
         {}\n{}\
         {}\n\n\
         Trailing prose.\n",
        counts[0].1,
        counts[1].1,
        super::BEGIN_MARKER,
        render_table(&rows),
        super::END_MARKER,
    );

    let errors = verify_readme(&sample, &rows).expect_err("stale button count must fail");
    assert!(
        errors.iter().any(|msg| msg.contains("readonly")),
        "expected failure naming `readonly`, got: {errors:?}"
    );

    let blessed = update_readme(&sample, &rows).expect("bless succeeds");
    assert!(verify_readme(&blessed, &rows).is_ok());
    assert!(blessed.starts_with("Intro prose.\n"));
    assert!(blessed.ends_with("Trailing prose.\n"));
    assert!(blessed.contains("— every one but the Timer |"));
}
