use super::{of_command, of_panel};
use crate::toolbar::Command;
use crawrad_actions::{KeymapScheme, Panel};

#[test]
fn a_command_says_its_name_and_its_keys() {
    let said = of_command(Command::Save, KeymapScheme::Modern);
    assert_eq!(said.as_deref(), Some("Save (Ctrl+S)"));
}

#[test]
fn every_command_of_the_toolbar_has_a_hint() {
    for command in Command::ALL {
        let said = of_command(*command, KeymapScheme::Classic);
        assert!(said.is_some_and(|s| !s.is_empty()), "{command:?}");
    }
}

#[test]
fn every_panel_names_its_icons() {
    for panel in Panel::ALL {
        assert!(!of_panel(*panel).is_empty(), "{panel:?}");
    }
}
