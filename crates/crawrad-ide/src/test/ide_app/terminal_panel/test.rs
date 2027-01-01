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

/// **A simple terminal, as VS Code's** (owner, 11/12/2026): the panel is
/// the terminal you type into, and the mockup's extras are gone -- each
/// comes back only real. A test, so none of them creeps back as a dummy.
#[test]
fn the_terminal_panel_is_a_terminal_you_type_into() {
    let panels = include_str!("../../../ide_app/panels/terminal.rs");
    assert!(
        panels.contains("pub CrawradPanelTerminal = <CrawradPanel> {"),
        "CrawradPanelTerminal DSL disappeared from panels/terminal.rs"
    );
    assert!(
        panels.contains("term_panes = <TermPanes>"),
        "the panel is not drawn by the terminal view: a label again?"
    );
    for gone in [
        "btn_term_ai",
        "term_ai_drawer",
        "term_sidebar_left",
        "term_search_bar",
        "cli_prompt_input",
        "lbl_pl_date",
        "term_sessions_sidebar",
        "btn_term_split",
    ] {
        assert!(
            !panels.contains(gone),
            "{gone} is back in the terminal, a mockup piece"
        );
    }
    let handler = include_str!("../../../ide_app/actions/terminal.rs");
    assert!(
        handler.contains(".gesture(actions)") && handler.contains("live.apply(gesture)"),
        "what is typed into the view does not reach the shell"
    );
    assert!(
        handler.contains("self.terminal.frame(b, g, a)")
            && include_str!("../../../../../crawrad-terminal/src/lib.rs")
                .contains("live.resize(pty::GridSize { columns, lines })"),
        "the shell is never told the panel's size, and wraps at 80 columns"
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
    assert_eq!(
        term.active_session().unwrap().title,
        ShellType::GitBash.display_name()
    );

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
        arrangement.contains("(id!(btn_term_stop), icon::Chrome::DebugStop)"),
        "nothing paints the Stop's icon as DebugStop, so the header would show \
         an empty square"
    );
    let handler = include_str!("../../../ide_app/actions/terminal.rs");
    assert!(
        handler.contains("btn_term_stop.button") && handler.contains("self.terminal.interrupt()"),
        "the Stop is not read, or it is read and does not interrupt -- a button \
         that does nothing when pressed is worse than no button"
    );
}

/// **Every icon in the terminal header is drawn, and every drawn one is
/// painted.** The header shipped seven buttons whose icon was a character --
/// 💬 ⚡ {} ⊟ ⊞ 🔍 🗑 -- that the font did not have: the owner saw seven
/// empty squares (11/12/2026).
#[test]
fn every_terminal_header_icon_is_drawn_and_painted() {
    let panels = include_str!("../../../ide_app/panels/terminal.rs");
    let arrangement = include_str!("../../../ide_app/arrangement.rs");
    let start = panels
        .find("term_header = <CrawradPanelHeader>")
        .expect("the header");
    let header = &panels[start..start + panels[start..].find("\n        }").expect("its end")];
    let drawn: Vec<&str> = header
        .lines()
        .filter(|l| l.contains("<CrawradDrawnIconButton>"))
        .filter_map(|l| l.trim().split(' ').next())
        .collect();
    assert!(
        drawn.len() >= 3,
        "the header lost its drawn icons: {drawn:?}"
    );
    for name in &drawn {
        assert!(
            arrangement.contains(&format!("(id!({name}), icon::Chrome::"))
                || arrangement.contains(&format!("id!({name}.icone.glyph)")),
            "{name} is drawn but nothing paints it: an empty square"
        );
    }
    assert!(
        !header.contains("<CrawradIconButton>"),
        "a header icon is a character from a font again"
    );
    // Nor anywhere in the panel: ↵ and ↑ sent the command and the prompt.
    let glyph_buttons: Vec<&str> = panels
        .lines()
        .filter(|l| l.contains("Button>") && l.contains("text: \""))
        .filter(|l| {
            let text = l.split("text: \"").nth(1).unwrap_or("");
            let text = text.split('"').next().unwrap_or("");
            !text.is_empty() && !text.chars().any(|c| c.is_ascii_alphanumeric())
        })
        .collect();
    assert!(
        glyph_buttons.is_empty(),
        "buttons whose only face is a font glyph: {glyph_buttons:?}"
    );
}

/// **Which page the terminal shows follows the model, every frame.** When
/// Problems joined the area the dock rebuilt the panel, the page went back
/// to its DSL default, and a live shell sat behind "No shell is open"
/// (seen 11/12/2026). A page kept as a switch is lost on any re-layout.
#[test]
fn the_terminal_page_follows_the_model() {
    let handler = include_str!("../../../ide_app/actions/terminal.rs");
    let refresh = handler
        .find("fn refresh_terminal")
        .expect("refresh_terminal");
    let body = &handler[refresh..];
    assert!(
        body.contains("let live = self.terminal.has_screen();")
            && body.contains("set_visible(cx, live)"),
        "the page is not derived from whether a shell is live"
    );
    assert!(
        !handler.contains("fn show_terminal_page"),
        "the page is a switch again"
    );
}

/// **The IDE does not act on a key the terminal took.** An arrow typed in
/// the shell also nudged the selected control on the form (11/12/2026).
#[test]
fn the_ide_leaves_the_terminals_keys_alone() {
    let events = include_str!("../../../ide_app/events.rs");
    let at = events.find("fn handle_key_down").expect("handle_key_down");
    let body = &events[at..at + 400];
    assert!(
        body.contains("term.keeps(ke)"),
        "the IDE acts on keys the terminal took"
    );
}

/// **Several shells, a session list, a split, and `+ ▾`** (#257): the panel
/// holds the working area as one widget, the arrow beside the plus opens
/// the choice of shells, and a row's asks and either pane's keys reach the
/// model -- the split pane's to the shell beside, not the shown one.
#[test]
fn the_terminal_has_sessions_a_split_and_a_shell_menu() {
    let panels = include_str!("../../../ide_app/panels/terminal.rs");
    for part in [
        "term_panes = <TermPanes>",
        "term_shell_menu = <ShellMenu>",
        "btn_term_shells",
    ] {
        assert!(panels.contains(part), "{part} left the terminal panel");
    }
    let handler = include_str!("../../../ide_app/actions/terminal.rs");
    assert!(
        handler.contains("self.terminal.on_row(ask)"),
        "a session row's ask is not answered"
    );
    assert!(
        handler.contains("self.terminal.live_for(beside)"),
        "the split pane's keys do not go to the shell beside"
    );
    assert!(
        handler.contains("self.terminal.frame(b, g, a)"),
        "the panes are not drawn each frame"
    );
}
