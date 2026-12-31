use crate::{PaneLayout, ShellType, SplitMode, TerminalCatalog, TerminalModel};

#[test]
fn terminal_model_lifecycle() {
    let mut term = TerminalModel::new();
    assert_eq!(term.sessions.len(), 1);
    assert!(term.active_session().unwrap().is_welcome);

    let idx = term.open_shell(ShellType::Pwsh, "D:\\CrawRAD");
    assert_eq!(idx, 1);
    assert_eq!(term.sessions.len(), 2);
    assert_eq!(term.active_session().unwrap().title, "pwsh");
    assert_eq!(term.active_session().unwrap().cwd, "D:\\CrawRAD");

    term.toggle_ai_drawer();
    assert!(term.ai_drawer_open);

    term.toggle_actions();
    assert!(term.actions_panel_open);
    assert!(!term.snippets_panel_open);

    term.toggle_snippets();
    assert!(term.snippets_panel_open);
    assert!(!term.actions_panel_open);

    term.toggle_search();
    assert!(term.search_open);

    term.close_session(idx);
    assert_eq!(term.sessions.len(), 1);
    assert!(term.active_session().unwrap().is_welcome);
}

#[test]
fn terminal_pane_splitting() {
    let mut layout = PaneLayout::default();
    assert_eq!(layout.mode, SplitMode::Single);
    assert_eq!(layout.panes.len(), 1);

    layout.split_horizontal("pwsh-1");
    assert_eq!(layout.mode, SplitMode::Horizontal);
    assert_eq!(layout.panes.len(), 2);

    layout.split_vertical("cmd-2");
    assert_eq!(layout.mode, SplitMode::Grid);
    assert_eq!(layout.panes.len(), 3);

    layout.close_pane(2);
    assert_eq!(layout.panes.len(), 2);
}

#[test]
fn terminal_model_multi_shell_and_splits() {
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

#[test]
fn terminal_catalog_defaults() {
    let actions = TerminalCatalog::default_actions();
    assert!(!actions.is_empty());
    assert!(actions.iter().any(|a| a.id == "git_pull"));
    assert!(actions.iter().any(|a| a.id == "build_debug"));

    let snippets = TerminalCatalog::default_snippets();
    assert!(!snippets.is_empty());
    assert!(snippets.iter().any(|s| s.id == "cargo_test"));
}

#[test]
fn terminal_session_append_output() {
    let mut term = TerminalModel::new();
    term.open_shell(ShellType::Pwsh, "C:\\Test");
    let session = term.active_session_mut().unwrap();
    let initial_len = session.buffer.len();
    session.append_output("line 1\nline 2");
    assert_eq!(session.buffer.len(), initial_len + 2);
}

/// **The welcome tab has nothing to interrupt, and the panel says so.**
///
/// The answer is what keeps the panel honest: a tab that is not a live shell
/// must not let the panel draw "stopped" over it.
#[test]
fn an_interrupt_over_a_tab_with_no_shell_answers_false() {
    let term = TerminalModel::new();
    assert!(
        term.active_session().unwrap().is_welcome,
        "a new panel opens on the welcome tab"
    );
    assert!(
        !term.interrupt(),
        "there is no shell on the welcome tab, so there was nothing to tell"
    );
}

/// **A live shell answers true**, which is the other half of the same rule.
#[test]
fn an_interrupt_over_a_live_shell_answers_true() {
    let mut term = TerminalModel::new();
    let shell = match cfg!(windows) {
        true => ShellType::Cmd,
        false => ShellType::GitBash,
    };
    term.open_live_shell(shell, ".");
    assert!(
        term.active_live().is_some(),
        "the host's own shell has to start"
    );
    assert!(term.interrupt(), "a live shell is something to tell");
}

/// **The session list numbers a name used twice**, shows the one chosen,
/// and closing a shell BEFORE the active one keeps the active one active
/// -- it used to slide onto its neighbour.
#[test]
fn the_session_list_numbers_shows_and_closes_the_right_shell() {
    let mut term = TerminalModel::new();
    term.open_shell(ShellType::Pwsh, "a");
    term.open_shell(ShellType::Cmd, "b");
    term.open_shell(ShellType::Pwsh, "c");
    let titles: Vec<String> = term.shell_rows().into_iter().map(|r| r.title).collect();
    assert_eq!(
        titles,
        ["pwsh", "cmd", "pwsh (2)"],
        "the Welcome page is not a shell"
    );
    assert!(term.shell_rows()[2].active, "the last opened is shown");

    term.show_shell(1);
    assert!(term.shell_rows()[1].active);
    assert_eq!(term.active_session().unwrap().cwd, "b");

    term.close_shell(0);
    let rows = term.shell_rows();
    assert_eq!(rows.len(), 2);
    assert!(
        rows[0].active,
        "cmd is still the one shown after a shell before it closed"
    );
    assert_eq!(term.active_session().unwrap().cwd, "b");
}

/// **Closing the shell on show shows another shell**, never the Welcome
/// page while shells are still open.
#[test]
fn closing_the_shown_shell_shows_another_one() {
    let mut term = TerminalModel::new();
    term.open_shell(ShellType::Pwsh, "a");
    term.open_shell(ShellType::Cmd, "b");
    term.show_shell(0);
    term.close_shell(0);
    assert!(
        !term.active_session().unwrap().is_welcome,
        "the Welcome page over an open shell"
    );
    assert_eq!(term.active_session().unwrap().cwd, "b");
    term.close_shell(0);
    assert!(
        term.active_session().unwrap().is_welcome,
        "no shell left: the Welcome page"
    );
}

/// **What the agent runs is listed after the shells, and read there**
/// (#258): a row per agent terminal, `running` then `done`; showing it
/// draws its output, and a pane cannot type into it.
#[test]
fn the_agents_terminals_are_listed_and_read_only() {
    use crate::agent::AgentTerminals;
    let mut term = TerminalModel::new();
    term.agent = AgentTerminals::isolated();
    let (cmd, args) = match cfg!(windows) {
        true => ("cmd", vec!["/c".to_string(), "set /a 20+3".to_string()]),
        false => ("sh", vec!["-c".to_string(), "echo $((20+3))".to_string()]),
    };
    let id = term
        .agent
        .create(cmd, &args, None, &[], None)
        .expect("starts");
    term.agent.wait_for_exit(&id);
    std::thread::sleep(std::time::Duration::from_millis(200));

    let list = term.session_list();
    assert_eq!(list.len(), 1, "no shell, one agent terminal");
    assert!(
        list[0].0.starts_with("agent  ") && list[0].0.ends_with("(done)"),
        "{:?}",
        list[0]
    );
    assert!(!term.has_screen(), "nothing on show until it is chosen");

    term.on_row(crawrad_term_screen::SessionAsk::Show(0));
    assert!(term.has_screen());
    let screen = term.frame(false, Some((80, 5)), 0).expect("its output");
    assert!(
        screen
            .rows
            .iter()
            .any(|r| r.iter().any(|run| run.text.trim() == "23"))
    );
    assert!(
        term.live_for(false).is_none(),
        "an agent's terminal is not typed into"
    );

    term.on_row(crawrad_term_screen::SessionAsk::Close(0));
    assert!(term.session_list().is_empty() && !term.has_screen());
}

/// **The agent's output is shown without its control sequences**: the
/// protocol says a client SHOULD neutralise them.
#[test]
fn an_agents_output_is_shown_without_control_sequences() {
    let screen = crate::agent::screen_of_text("\u{1b}[31mred\u{1b}[0m\r\nok\u{7}\n", 10);
    let text: Vec<&str> = screen.rows.iter().map(|r| r[0].text.as_str()).collect();
    assert_eq!(text, ["red", "ok"]);
}

/// **The header's trash closes the shell on show, not all of them** (the
/// owner, 11/12/2026: "não deveria só o selecionado ser excluído?"). Kill
/// All is the Terminal menu's, as in VS Code.
#[test]
fn the_trash_closes_only_the_shell_on_show() {
    let mut term = TerminalModel::new();
    term.open_shell(ShellType::Pwsh, "a");
    term.open_shell(ShellType::Cmd, "b");
    term.open_shell(ShellType::Wsl, "c");
    term.show_shell(1);
    term.close_active();
    let left: Vec<String> = term.shell_rows().into_iter().map(|r| r.title).collect();
    assert_eq!(left, ["pwsh", "wsl"], "only cmd, the one on show, closed");
    assert!(!term.active_session().unwrap().is_welcome);
}

/// **A shell that would not start says why**, on its tab and to the status
/// bar; a running one says nothing.
#[test]
fn a_refused_shell_says_why() {
    let mut term = TerminalModel::new();
    assert_eq!(term.refused(), None, "the Welcome page refused nothing");
    term.open_shell(ShellType::Pwsh, "a");
    term.sessions
        .last_mut()
        .unwrap()
        .buffer
        .push("pwsh could not be started".into());
    assert_eq!(term.refused().as_deref(), Some("pwsh could not be started"));
}
