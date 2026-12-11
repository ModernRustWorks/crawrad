//! Actions for the terminal panel: a simple terminal, as VS Code's (#200).

use super::super::*;
use makepad_code_editor::term_sessions::TermPanesWidgetRefExt;

impl IdeApp {
    pub(in super::super) fn handle_terminal_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let term_panel = self.painel(Panel::Terminal);
        if term_panel.is_empty() {
            return;
        }
        let clicked = |path: &[LiveId]| term_panel.button(path).clicked(actions);
        let shells = [
            (
                ShellType::Pwsh,
                clicked(id!(term_header.btn_term_new.button)) || clicked(id!(btn_card_pwsh)),
            ),
            (ShellType::Cmd, clicked(id!(btn_card_cmd))),
            (ShellType::Wsl, clicked(id!(btn_card_wsl))),
            (ShellType::GitBash, clicked(id!(btn_card_bash))),
        ];
        if let Some((shell, _)) = shells.into_iter().find(|(_, clicked)| *clicked) {
            term_panel.view(id!(term_shell_menu)).set_visible(cx, false);
            self.open_shell_here(cx, shell);
        } else if clicked(id!(term_header.btn_term_stop.button)) {
            self.stop_terminal();
        } else if clicked(id!(term_header.btn_term_trash.button)) {
            self.terminal_command(cx, crawrad_actions::TerminalCommand::KillAll);
        } else if clicked(id!(term_header.btn_term_shells.button)) {
            let menu = term_panel.view(id!(term_shell_menu));
            menu.set_visible(cx, !menu.visible());
        } else if let Some(ask) = term_panel.term_panes(id!(term_panes)).asked(actions) {
            self.terminal.on_row(ask);
        } else if let Some((gesture, beside)) =
            term_panel.term_panes(id!(term_panes)).gesture(actions)
            && let Some(live) = self.terminal.live_for(beside)
            && let Some(text) = live.apply(gesture)
        {
            cx.copy_to_clipboard(&text);
        }
    }

    /// The Terminal menu's commands, through the panel buttons' own steps.
    pub(crate) fn terminal_command(&mut self, cx: &mut Cx, cmd: crawrad_actions::TerminalCommand) {
        use crawrad_actions::TerminalCommand as Cmd;
        match cmd {
            Cmd::New => self.open_shell_here(cx, ShellType::Pwsh),
            Cmd::Stop => self.stop_terminal(),
            Cmd::KillAll => self.terminal.close_all(),
        }
    }

    /// A shell in the open file's folder, else the project's, with the
    /// keyboard in it -- so what is typed next goes to the shell.
    fn open_shell_here(&mut self, cx: &mut Cx, shell: ShellType) {
        let root = self.raiz();
        let here = crawrad_terminal::start_folder(self.host.active_file(), root.as_deref());
        let cwd = shell.cwd_for(&here);
        self.terminal.open_live_shell(shell, &cwd);
        if self.terminal.active_live().is_none() {
            self.status = self
                .terminal
                .sessions
                .last()
                .and_then(|s| s.buffer.last().cloned());
        }
        self.show_panel(cx, Panel::Terminal);
        self.painel(Panel::Terminal)
            .terminal_view(id!(term_view))
            .focus(cx);
    }

    /// Ctrl+C to what the panel started (#200), or says nothing runs.
    fn stop_terminal(&mut self) {
        let nothing = "this tab is not running anything to stop";
        self.status = (!self.terminal.interrupt()).then(|| nothing.to_string());
    }

    /// **Shows what the running shell has written since the last frame**
    /// (#168), and tells the shell the size the panel has.
    ///
    /// The view redraws only when the screen CHANGED: an idle terminal
    /// must not cost a core.
    #[note("ide-app-actions-terminal-ideapp-refresh-terminal")]
    pub(crate) fn refresh_terminal(&mut self, cx: &mut Cx) {
        // The page FOLLOWS the model: a re-laid dock rebuilds the panel,
        // and a page kept as a switch came back as "no shell" over a live one.
        let main = self.painel(Panel::Terminal).view(id!(term_main_area));
        let live = self.terminal.active_live().is_some();
        main.view(id!(term_welcome_view)).set_visible(cx, !live);
        main.view(id!(term_active_view)).set_visible(cx, live);
        let (rows, split) = (self.terminal.session_list(), self.terminal.split.is_some());
        let panes = self.painel(Panel::Terminal).term_panes(id!(term_panes));
        panes.frame(cx, rows, split, &mut |b, g, a| self.terminal.frame(b, g, a));
    }
}
