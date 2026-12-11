use makepad_widgets::*;

live_design! {
    link crawrad_panels;

    use link::widgets::*;
    use link::theme::*;
    use link::shaders::*;
    use link::crawrad_theme::*;
    use makepad_code_editor::term_sessions::*;

    // **A simple terminal, as VS Code's** (#200). The owner, 11/12/2026:
    // "um terminal simples a princípio, depois evoluir em cada recurso".
    // The mockup's AI drawer, quick actions, snippets, search, split, fake
    // clock, command box and SESSIONS column left; each comes back real.
    pub CrawradPanelTerminal = <CrawradPanel> {
        width: Fill, height: Fill,
        flow: Down,

        term_header = <CrawradPanelHeader> {
            term_hdr_spacer = <CrawradFiller> {}
            // Every icon is drawn ink: a glyph borrowed from a font came out empty.
            btn_term_new = <CrawradDrawnIconButton> {}
            btn_term_shells = <CrawradDrawnIconButton> {}
            btn_term_stop = <CrawradDrawnIconButton> { margin: { left: (CRAWRAD_ESPACO_XS) } }
            btn_term_trash = <CrawradDrawnIconButton> { margin: { left: (CRAWRAD_ESPACO_XS) } }
            btn_panel_close = <CrawradDrawnPanelClose> {}
        }

        // The arrow beside the plus: which shell to open (#257).
        term_shell_menu = <View> {
            width: Fill, height: Fit, visible: false, flow: Right,
            padding: { left: (CRAWRAD_MARGEM_PAINEL), bottom: (CRAWRAD_ESPACO_S) },
            spacing: (CRAWRAD_ESPACO_S),
            btn_card_pwsh = <CrawradButton> { text: "PowerShell" }
            btn_card_cmd = <CrawradButton> { text: "Command Prompt" }
            btn_card_wsl = <CrawradButton> { text: "WSL" }
            btn_card_bash = <CrawradButton> { text: "Git Bash" }
        }
        term_main_area = <View> {
            width: Fill, height: Fill,
            term_welcome_view = <View> {
                width: Fill, height: Fill, align: { x: 0.5, y: 0.35 },
                <CrawradLabelMuted> { text: "No shell is open: the plus opens one, the arrow beside it chooses which." }
            }
            // The shell, the one split beside it, and the list of all (#257).
            term_active_view = <View> {
                width: Fill, height: Fill, visible: false,
                term_panes = <TermPanes> {
                    // the panel paints the paper, with its rounded corners
                    term_view = { draw_bg: { color: (CRAWRAD_TRANSPARENTE) } draw_text: { text_style: <THEME_FONT_TERMINAL> {} } }
                    term_view_b = { draw_bg: { color: (CRAWRAD_TRANSPARENTE) } draw_text: { text_style: <THEME_FONT_TERMINAL> {} } }
                }
            }
        }
    }

}
