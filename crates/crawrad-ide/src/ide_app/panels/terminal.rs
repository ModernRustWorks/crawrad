use makepad_widgets::*;

live_design! {
    link crawrad_panels;

    use link::widgets::*;
    use link::theme::*;
    use link::shaders::*;
    use link::crawrad_theme::*;
    use makepad_code_editor::terminal_view::*;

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
            btn_term_stop = <CrawradDrawnIconButton> { margin: { left: (CRAWRAD_ESPACO_XS) } }
            btn_term_trash = <CrawradDrawnIconButton> { margin: { left: (CRAWRAD_ESPACO_XS) } }
            btn_panel_close = <CrawradDrawnPanelClose> {}
        }

        term_main_area = <View> {
            width: Fill, height: Fill,
            flow: Down,

            // No shell yet: which one to open.
            term_welcome_view = <View> {
                width: Fill, height: Fill,
                flow: Down,
                align: { x: 0.5, y: 0.35 },
                spacing: (CRAWRAD_ESPACO_M),
                term_welcome_sub = <CrawradLabelMuted> { text: "No shell is open. Open one:" }
                term_cards_row = <View> {
                    flow: Right, width: Fit, height: Fit,
                    spacing: (CRAWRAD_ESPACO_S),
                    btn_card_pwsh = <CrawradButton> { text: "PowerShell" }
                    btn_card_cmd = <CrawradButton> { text: "Command Prompt" }
                    btn_card_wsl = <CrawradButton> { text: "WSL" }
                    btn_card_bash = <CrawradButton> { text: "Git Bash" }
                }
            }

            term_active_view = <View> {
                width: Fill, height: Fill,
                visible: false,
                term_view = <TerminalView> {
                    // the panel paints the paper, with its rounded corners
                    draw_bg: { color: (CRAWRAD_TRANSPARENTE) }
                    draw_text: { text_style: <THEME_FONT_TERMINAL> {} }
                }
            }
        }
    }

}
