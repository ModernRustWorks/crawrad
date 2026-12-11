//! Actions for the Aefos Terminal panel (shells, tabs, CLI execution, shortcuts).

use super::super::*;

impl IdeApp {
    pub(in super::super) fn handle_terminal_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let term_panel = self.painel(Panel::Terminal);
        let buffer = term_panel.label(id!(lbl_term_buffer));
        if term_panel.is_empty() {
            return;
        }

        let clicked = |path: &[LiveId]| term_panel.button(path).clicked(actions);
        let shells = [
            (
                ShellType::Pwsh,
                clicked(id!(term_header.btn_term_new))
                    || clicked(id!(btn_card_pwsh))
                    || clicked(id!(term_sessions_sidebar.btn_sess_pwsh)),
            ),
            (
                ShellType::Cmd,
                clicked(id!(btn_card_cmd)) || clicked(id!(term_sessions_sidebar.btn_sess_cmd)),
            ),
            (
                ShellType::Wsl,
                clicked(id!(btn_card_wsl)) || clicked(id!(term_sessions_sidebar.btn_sess_wsl)),
            ),
            (
                ShellType::GitBash,
                clicked(id!(btn_card_bash)) || clicked(id!(term_sessions_sidebar.btn_sess_bash)),
            ),
        ];

        if let Some((shell, _)) = shells.into_iter().find(|(_, clicked)| *clicked) {
            self.open_shell_here(cx, shell);
            return;
        }

        if clicked(id!(term_sessions_sidebar.btn_sess_welcome)) {
            self.show_terminal_page(cx, false);
        } else if clicked(id!(term_header.btn_term_ai)) {
            self.terminal.toggle_ai_drawer();
            term_panel
                .view(id!(term_main_area.term_ai_drawer))
                .set_visible(cx, self.terminal.ai_drawer_open);
        } else if clicked(id!(term_header.btn_term_actions))
            || clicked(id!(term_header.btn_term_snippets))
        {
            let vis = term_panel.view(id!(term_body.term_sidebar_left)).visible();
            term_panel
                .view(id!(term_body.term_sidebar_left))
                .set_visible(cx, !vis);
        } else if clicked(id!(term_header.btn_term_search)) {
            let vis = term_panel.view(id!(term_search_bar)).visible();
            term_panel.view(id!(term_search_bar)).set_visible(cx, !vis);
        } else if clicked(id!(term_search_bar.btn_search_close)) {
            term_panel.view(id!(term_search_bar)).set_visible(cx, false);
        } else if term_panel
            .button(id!(term_header.btn_term_stop.button))
            .clicked(actions)
        {
            self.stop_terminal();
        } else if clicked(id!(term_header.btn_term_trash)) {
            self.terminal.close_all();
            self.show_terminal_page(cx, false);
        } else if clicked(id!(btn_cli_run)) {
            let inp = term_panel.text_input(id!(cli_prompt_input));
            let cmd = inp.text();
            if !cmd.trim().is_empty() {
                // **Typed into the shell that is already running** (#168),
                // so `cd` sticks and a variable survives -- which is the
                // difference between a terminal and a command runner.
                self.terminal.send_line(&cmd);
                inp.set_text(cx, "");
            }
        } else if term_panel
            .button(id!(term_main_area.term_ai_drawer.btn_term_ai_send))
            .clicked(actions)
        {
            let inp = term_panel.text_input(id!(term_main_area.term_ai_drawer.term_ai_input));
            let prompt = inp.text();
            if !prompt.trim().is_empty() {
                let mut cur = buffer.text();
                cur.push_str(&format!("\n🤖 Dispatched to AI Copilot: {prompt}\nPS > "));
                buffer.set_text(cx, &cur);
                inp.set_text(cx, "");
                self.execute_ai_prompt(cx, &prompt);
            }
        } else {
            for (btn_id, act_key) in [
                (id!(term_body.term_sidebar_left.btn_act_pull), "pull"),
                (id!(term_body.term_sidebar_left.btn_act_push), "push"),
                (id!(term_body.term_sidebar_left.btn_act_build), "build"),
                (id!(term_body.term_sidebar_left.btn_act_tasks), "tasks"),
                (id!(term_body.term_sidebar_left.btn_act_cargo_test), "test"),
            ] {
                if term_panel.button(btn_id).clicked(actions)
                    && let Some(cmd) = crawrad_terminal::actions::quick_action_command(act_key)
                {
                    // For real, in a shell -- never a printed answer.
                    if self.terminal.active_live().is_none() {
                        self.open_shell_here(cx, ShellType::Pwsh);
                    }
                    self.terminal.send_line(cmd);
                    break;
                }
            }
        }
    }
}

impl IdeApp {
    /// The Terminal menu's commands, through the panel buttons' own steps.
    pub(crate) fn terminal_command(&mut self, cx: &mut Cx, cmd: crawrad_actions::TerminalCommand) {
        use crawrad_actions::TerminalCommand as Cmd;
        match cmd {
            Cmd::New => self.open_shell_here(cx, ShellType::Pwsh),
            Cmd::Stop => self.stop_terminal(),
            Cmd::KillAll => {
                self.terminal.close_all();
                self.show_terminal_page(cx, false);
            }
        }
    }

    /// A shell in the open file's folder, else the project's.
    fn open_shell_here(&mut self, cx: &mut Cx, shell: ShellType) {
        let root = self.raiz();
        let here = crawrad_terminal::start_folder(self.host.active_file(), root.as_deref());
        let cwd = shell.cwd_for(&here);
        self.terminal.open_live_shell(shell, &cwd);
        self.show_panel(cx, Panel::Terminal);
        self.show_terminal_page(cx, true);
        let panel = self.painel(Panel::Terminal);
        panel
            .label(id!(lbl_pl_cwd))
            .set_text(cx, &format!("📁 {cwd}"));
        panel
            .label(id!(lbl_term_buffer))
            .set_text(cx, &shell.welcome_banner(&cwd));
    }

    /// Ctrl+C to what the panel started (#200), or says nothing runs.
    fn stop_terminal(&mut self) {
        let nothing = "this tab is not running anything to stop";
        self.status = (!self.terminal.interrupt()).then(|| nothing.to_string());
    }

    /// The terminal's live page, or its welcome page.
    fn show_terminal_page(&mut self, cx: &mut Cx, live: bool) {
        let main = self.painel(Panel::Terminal).view(id!(term_main_area));
        main.view(id!(term_welcome_view)).set_visible(cx, !live);
        main.view(id!(term_active_view)).set_visible(cx, live);
    }

    /// **Shows what the running shell has written since the last frame**
    /// (#168).
    ///
    /// Only when it CHANGED: writing the same text every frame would ask
    /// Makepad to redraw for ever, and an idle terminal would cost a core.
    #[note("ide-app-actions-terminal-ideapp-refresh-terminal")]
    pub(crate) fn refresh_terminal(&mut self, cx: &mut Cx) {
        let Some(text) = self.terminal.active_text() else {
            return;
        };
        if self.terminal_shown.as_deref() == Some(text.as_str()) {
            return;
        }
        self.terminal_shown = Some(text.clone());
        self.painel(Panel::Terminal)
            .label(id!(lbl_term_buffer))
            .set_text(cx, &text);
    }
}
