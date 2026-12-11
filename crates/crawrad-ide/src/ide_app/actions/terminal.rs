//! Actions for the terminal panel: a simple terminal, as VS Code's (#200).

use super::super::*;
use crawrad_terminal::paint::{Ink, Underline};
use makepad_code_editor::terminal_view::{TermInk, TermRun, TermScreen, TerminalViewWidgetRefExt};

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
            self.open_shell_here(cx, shell);
        } else if clicked(id!(term_header.btn_term_stop.button)) {
            self.stop_terminal();
        } else if clicked(id!(term_header.btn_term_trash.button)) {
            self.terminal_command(cx, crawrad_actions::TerminalCommand::KillAll);
        } else if let Some(bytes) = term_panel.terminal_view(id!(term_view)).sent(actions)
            && let Some(live) = self.terminal.active_live()
        {
            // typed INTO the terminal: each key, as a terminal sends it
            live.send(&bytes);
        }
    }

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
        self.show_terminal_page(cx, true);
        self.painel(Panel::Terminal)
            .terminal_view(id!(term_view))
            .focus(cx);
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
    /// (#168), and tells the shell the size the panel has.
    ///
    /// The view redraws only when the screen CHANGED: an idle terminal
    /// must not cost a core.
    #[note("ide-app-actions-terminal-ideapp-refresh-terminal")]
    pub(crate) fn refresh_terminal(&mut self, cx: &mut Cx) {
        let view = self.painel(Panel::Terminal).terminal_view(id!(term_view));
        if let Some((columns, lines)) = view.grid() {
            self.terminal
                .resize(crawrad_terminal::pty::GridSize { columns, lines });
        }
        if let Some(live) = self.terminal.active_live() {
            view.set_screen(cx, for_view(live.screen(view.above())));
        }
    }
}

/// The engine's screen in the view's own terms: the view is MIT and ships
/// in user apps, the engine is GPL, so only the IDE sees both.
fn for_view(screen: crawrad_terminal::pty::Screenful) -> TermScreen {
    let ink = |i: Ink| match i {
        Ink::Foreground => TermInk::Foreground,
        Ink::Background => TermInk::Background,
        Ink::Slot(n) => TermInk::Slot(n),
        Ink::Rgb { red, green, blue } => TermInk::Rgb(red, green, blue),
    };
    let run = |r: crawrad_terminal::paint::Run| TermRun {
        ink: ink(r.style.ink),
        paper: ink(r.style.paper),
        bold: r.style.bold,
        dim: r.style.dim,
        underline: r.style.underline != Underline::None,
        text: r.text,
    };
    let rows = screen
        .rows
        .into_iter()
        .map(|row| row.into_iter().map(run).collect());
    TermScreen {
        rows: rows.collect(),
        cursor: screen.cursor,
        history: screen.history,
    }
}
