//! Tests and static gates for the Integrated Terminal panel (Aefos Terminal).

use super::casca::CASCA;
use crawrad_terminal::{PaneLayout, ShellType, SplitMode, TerminalModel};

#[test]
fn terminal_panel_is_in_dock_dsl() {
    assert!(
        CASCA.contains("PanelTerminal = <CrawradPanelTerminal> {}"),
        "PanelTerminal template is not instantiated in the shell dock"
    );
    assert!(
        CASCA.contains("tab_terminal = Tab {"),
        "tab_terminal tab is not declared in the shell dock"
    );
}

#[test]
fn terminal_panel_has_actions_and_ai_drawer() {
    let panels = include_str!("../../../ide_app/panels/terminal.rs");
    assert!(
        panels.contains("pub CrawradPanelTerminal = <CrawradPanel> {"),
        "CrawradPanelTerminal DSL disappeared from panels/terminal.rs"
    );
    assert!(
        panels.contains("btn_term_new"),
        "button btn_term_new is not declared in the terminal"
    );
    assert!(
        panels.contains("btn_term_ai"),
        "button btn_term_ai is not declared in the terminal"
    );
    assert!(
        panels.contains("term_ai_drawer"),
        "drawer term_ai_drawer is not declared in the terminal"
    );
    assert!(
        panels.contains("term_search_bar"),
        "bar term_search_bar is not declared in the terminal"
    );
    assert!(
        panels.contains("term_sidebar_left"),
        "side bar term_sidebar_left for actions/snippets disappeared"
    );
}

#[test]
fn terminal_model_supports_multiple_shells_and_splits() {
    let mut term = TerminalModel::new();
    assert_eq!(term.sessions.len(), 1);
    assert!(term.active_session().unwrap().is_welcome);

    term.open_shell(ShellType::Pwsh, "D:\\CrawRAD");
    assert_eq!(term.active_session().unwrap().title, "pwsh");

    term.open_shell(ShellType::Cmd, "D:\\CrawRAD");
    assert_eq!(term.active_session().unwrap().title, "cmd");

    term.open_shell(ShellType::Wsl, "/mnt/d/CrawRAD");
    assert_eq!(term.active_session().unwrap().title, "wsl");

    term.open_shell(ShellType::GitBash, "/d/CrawRAD");
    assert_eq!(term.active_session().unwrap().title, "git-bash");

    assert_eq!(term.sessions.len(), 5);

    let mut layout = PaneLayout::default();
    layout.split_horizontal("pwsh-1");
    layout.split_vertical("cmd-1");
    assert_eq!(layout.mode, SplitMode::Grid);
    assert_eq!(layout.panes.len(), 3);
}

/// **The Stop is in the header, it is drawn, and it is wired** (#200).
///
/// Three assertions and not one, because each failure is a different bug and
/// two of them are invisible: a button nobody paints is an empty square, and
/// a button nobody reads is a square that does nothing when pressed. Source
/// Control shipped with exactly that for a while.
#[test]
fn the_terminal_header_has_a_stop_that_is_drawn_and_read() {
    let panels = include_str!("../../../ide_app/panels/terminal.rs");
    assert!(
        panels.contains("btn_term_stop = <CrawradDrawnIconButton>"),
        "the Stop is not declared in the terminal header, or it is not a DRAWN \
         icon -- the owner's rule is ink, not a character from a font"
    );
    let arrangement = include_str!("../../../ide_app/arrangement.rs");
    assert!(
        arrangement.contains("btn_term_stop.icone.glyph"),
        "nothing paints the Stop's icon, so the header would show an empty square"
    );
    assert!(
        arrangement.contains("icon::Chrome::DebugStop"),
        "the Stop is painted with some other role than DebugStop"
    );
    let handler = include_str!("../../../ide_app/actions/terminal.rs");
    assert!(
        handler.contains("btn_term_stop.button") && handler.contains("self.terminal.interrupt()"),
        "the Stop is not read, or it is read and does not interrupt -- a button \
         that does nothing when pressed is worse than no button"
    );
}
