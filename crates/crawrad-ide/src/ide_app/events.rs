//! The window's events: `MatchEvent` and `AppMain` (`handle_event`).
//! Cut out of `ide_app.rs` as a pure move, as `chat.rs` and `build.rs` were.

use super::*;
use crawrad_note::note;
use crawrad_runtime_makepad::window::pressed_outside;

impl MatchEvent for IdeApp {
    fn handle_startup(&mut self, cx: &mut Cx) {
        // The keymap is a preference; the generator target is the project's.
        let pref = crawrad_project::workspace::read_preferences();
        self.esquema_teclado = pref.keymap_scheme;
        self.auto_save = pref.auto_save;
        self.designer.grid = pref.designer_grid as f32;
        (self.designer.snap, self.ver_grade) = (pref.designer_snap, pref.designer_show_grid);
        self.show_tab_order = pref.designer_show_tab_order;
        self.zoom = pref.designer_scale as f32;
        teclado::set_active_scheme(pref.keymap_scheme);
        self.carregar(cx);
        // A folder on the command line is a project to open, not a form.
        let folder = std::env::args().nth(1).map(PathBuf::from);
        if let Some(dir) = folder.filter(|p| p.is_dir()) {
            self.open_project(cx, Some(dir));
        }
        self.aplicar_tema_editor(cx);
        // The remembered Designer zoom reaches the canvas, not just the number.
        self.aplicar_zoom(cx);
        self.apply_history_settings();
        self.montar_cromo(cx);
        if let Some(root) = self.desktop_root.clone() {
            self.restore_desktop(cx, &root, true);
        }
        self.refresh_notes(cx);
        self.refresh_source_control(cx);
        // Window bounds are fitted in handle_event via fit_on_screen_once.
    }

    #[note("ide-app-events-ideapp-handle-draw-2d")]
    fn handle_draw_2d(&mut self, cx: &mut Cx2d) {
        self.draw_2d(cx);
    }

    #[note("ide-app-events-ideapp-handle-key-down")]
    fn handle_key_down(&mut self, cx: &mut Cx, ke: &KeyEvent) {
        let term = self.painel(Panel::Terminal).terminal_view(id!(term_view));
        let field = self.campo_focado.as_ref().map(|c| c.area());
        if field.is_some_and(|a| cx.has_key_focus(a)) || term.keeps(ke) {
            return;
        }
        self.tecla(cx, ke, false);
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        self.handle_input_actions(cx, actions);
        self.handle_menu_actions(cx, actions);
        self.handle_editor_actions(cx, actions);
        self.handle_designer_actions(cx, actions);
        self.handle_panels_actions(cx, actions);
        self.handle_history_actions(cx, actions);
        self.flow_actions(cx, actions);
        self.handle_welcome_actions(cx, actions);
        self.handle_chat_actions(cx, actions);
        self.handle_terminal_actions(cx, actions);
        self.handle_dialog_actions(cx, actions);
    }
}

impl AppMain for IdeApp {
    #[note("ide-app-events-ideapp-handle-event")]
    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        // The graphics driver restarted: save the unsaved work, reopen (#363).
        #[cfg(windows)]
        if let Some(why) = makepad_widgets::makepad_platform::os::d3d11::device_lost() {
            let edits = self.host.editor_edits();
            crawrad_project::reopen::after_device_lost(why, &self.recover, edits);
        }
        if matches!(event, Event::MouseDown(_) | Event::KeyDown(_)) {
            ask_path::by_person();
        }
        // The turning icon alone: nothing else of the IDE waits for it (#535).
        if self.spin_lsp_icon(cx, event) {
            return;
        }
        // For the answers that do not wake the window, as the AI agent's (#535).
        let pulse = self.pulse.is_event(event).is_some();
        let event = if pulse { &Event::Signal } else { event };
        match event {
            Event::MouseDown(_) => self.mouse_down = true,
            Event::MouseUp(_) => self.mouse_down = false,
            _ => {}
        }
        let escalado = self.com_ponteiro_na_escala(cx, event);
        let event = escalado.as_ref().unwrap_or(event);
        if self.pointer_outside_modal(cx, event) {
            return;
        }
        self.ask_before_closing(cx, event);
        if self.mcp_rx.is_none() {
            self.iniciar_mcp(cx);
        }
        self.fit_on_screen_once(cx);
        if !self.fit_on_screen_pending
            && maximize::followed(event, &mut self.maximizada, &mut self.restore_to)
        {
            self.show_window_button(cx);
        }
        self.restore_desktop_tabs(cx);
        let welcome = id!(designer_row.welcome_container);
        if self.host.center() == Center::Welcome
            && !self.painel(Panel::Design).view(welcome).visible()
        {
            self.show_welcome(cx);
        }
        if self.initial_sync && !matches!(event, Event::Startup) {
            self.initial_sync = false;
            self.pulse = cx.start_interval(0.25);
            self.reabrir_no_canvas(cx);
            if self.status.is_none() {
                self.status = crawrad_project::reopen::startup_notice();
            }
            self.sincronizar(cx);
            self.montar_cromo(cx);
            self.warm_up_list_rows(cx);
            // The interface zoom the owner left (an IDE setting), now that the
            // window knows its DPI.
            let scale = crawrad_project::workspace::read_preferences().ide_scale;
            if scale != self.zoom_da_ide {
                self.set_ide_zoom(cx, scale);
                self.sincronizar(cx);
            }
            self.check_environment_on_startup(cx);
        }
        if let Event::WindowDragQuery(dq) = event {
            if self.point_in_window_drag(cx, dq.abs) {
                dq.response.set(WindowDragQueryResponse::Caption);
                cx.set_cursor(MouseCursor::Default);
            }
            return;
        }
        if tab_strip::wheel(cx, event, &self.tab_list()) {
            return;
        }
        if let Event::MouseMove(mm) = event {
            self.menu_under(cx, mm.abs);
            self.follow_hint(cx, mm.abs);
            self.hint_form_check_pin(cx, mm.abs);
            if (self.tab_strip).hover(cx, &self.tab_list(), id!(tab_close), mm.abs) {
                self.redraw_editor_tabs(cx);
            }
            // Back to the arrow only on LEAVING our divisor: a dock splitter sets
            // its own resize cursor once, on hover-in, and a reset every move undid it.
            let on_divisor = self.arrastando_divisor || self.mouse_no_divisor(cx, mm.abs);
            if on_divisor || self.cursor_on_divisor {
                let cursor = [MouseCursor::Default, MouseCursor::ColResize];
                cx.set_cursor(cursor[usize::from(on_divisor)]);
            }
            self.cursor_on_divisor = on_divisor;
        }
        if let Event::MouseUp(_) = event {
            self.arrastando_divisor = false;
        }
        if self.menu_keys(cx, event) || self.enter_no_editor_somente_leitura(cx, event) {
            return;
        }
        if let Event::KeyDown(k) = event
            && teclado::is_paste(k.key_code, &k.modifiers)
            && self.chat_prompt_focused(cx)
            && self.paste_image_into_chat(cx)
        {
            return;
        }
        if self.slash_popup_keys(cx, event) || self.tecla_do_editor_de_texto(cx, event) {
            return;
        }
        if let Event::TextInput(_) = event
            && self.complete.ignorar_proximo_text_input
        {
            self.complete.ignorar_proximo_text_input = false;
            return;
        }
        if self.match_event_with_draw_2d(cx, event).is_ok() {
            self.fit_title(cx);
            return;
        }
        if self.follow_panel_drag(cx, event) {
            return;
        }
        let canvas = self.canvas();
        match event.drag_hits(cx, canvas.area()) {
            DragHit::Drag(f) if classe_arrastada(&f.items).is_some() => {
                *f.response.lock().unwrap() = DragResponse::Copy;
            }
            DragHit::Drop(f) => {
                let ponto = canvas.borrow::<DesignCanvas>().map(|c| {
                    crawrad_runtime_makepad::canvas::point_in_design(&c.transformacao(), f.abs)
                });
                if let (Some(classe), Some(at), Some(d)) =
                    (classe_arrastada(&f.items), ponto, self.host.doc())
                {
                    self.colocar(cx, self.designer.placing(d.ir(), &classe, at, at));
                    self.tool_armed = None;
                    self.status = None;
                }
            }
            _ => {}
        }

        if let Event::MouseDown(md) = event {
            if self.mouse_no_divisor(cx, md.abs) {
                self.arrastando_divisor = true;
                cx.set_cursor(MouseCursor::ColResize);
            }
            if self.open_menu.is_some() && !self.point_in_menu(cx, md.abs) {
                self.close_menu(cx);
            }
            let code = self.painel(Panel::Design).widget(id!(code_container));
            let list = code.view(id!(completion_box));
            if self.complete.aberto && pressed_outside(cx, &list, md.abs) {
                self.complete.aberto = false;
                self.draw_autocomplete(cx);
                cx.redraw_all();
            }
            // the history list closes on a click outside it and its clock button
            let (chat, at) = (self.painel(Panel::Chat), md.abs);
            let (popup, clock) = (
                chat.view(id!(ai_history_popup)),
                chat.button(id!(btn_ai_history)),
            );
            let list = popup.area().rect(cx);
            if popup.visible() && !list.contains(at) && !clock.area().rect(cx).contains(at) {
                self.close_history(cx);
            }
            // Each chat popup closes on a press outside itself and its anchor;
            // both are checked, so two open popups both close.
            let anchors = [
                (
                    id!(ai_context_popup),
                    self.chat_tool("btn_ai_attach").area().rect(cx),
                ),
                (
                    id!(ai_slash_popup),
                    self.get_chat_prompt_input().area().rect(cx),
                ),
            ];
            for (popup_id, anchor) in anchors {
                let popup = self.painel(Panel::Chat).view(popup_id);
                if pressed_outside(cx, &popup, md.abs) && !anchor.contains(md.abs) {
                    popup.set_visible(cx, false);
                    self.painel(Panel::Chat).redraw(cx);
                }
            }
            if md.button.is_primary() {
                let duplo = crawrad_runtime_makepad::canvas::is_double_tap(
                    self.ultimo_toque,
                    md.abs,
                    md.time,
                );
                self.ultimo_toque = Some((md.abs, md.time));
                if duplo && let Some(i) = self.event_line_at(md.abs) {
                    self.abrir_handler_da_linha(cx, i);
                }
            }
            if md.button.is_secondary() {
                let alvo = self
                    .painel_do_trilho_em(md.abs)
                    .or_else(|| self.painel_no_corpo_em(cx, &self.arranjo(), md.abs));
                if alvo == Some(Panel::Explorer)
                    && !self
                        .rail_rects
                        .iter()
                        .any(|(p, r)| *p == Panel::Explorer && r.contains(md.abs))
                {
                    let row = self
                        .explorer_rects
                        .iter()
                        .find(|(_, r)| r.contains(md.abs))
                        .and_then(|&(i, _)| self.explorer_row_targets.get(i).cloned().flatten());
                    let root = || self.resolver_caminho_do_explorer(std::path::Path::new(""));
                    let target = row.unwrap_or_else(|| (root(), true));
                    self.open_menu = Some(Aberto::ExplorerContext {
                        is_dir: target.1,
                        em: md.abs,
                    });
                    self.explorer_context_target = Some(target);
                    self.show_menu(cx);
                } else if let Some(row) = self.inherited_event_line_at(md.abs) {
                    self.open_menu = Some(Aberto::EventContext { row, em: md.abs });
                    self.show_menu(cx);
                } else if alvo == Some(Panel::Design)
                    && (self.open_editor_menu(cx, md.abs) || self.open_component_menu(cx, md.abs))
                {
                } else if let Some(painel) = alvo {
                    self.open_menu = Some(Aberto::Painel { painel, em: md.abs });
                    self.show_menu(cx);
                }
            }
        }
        if matches!(event, Event::Signal) {
            self.bombear_pacotes(cx);
            self.bombear_criacao(cx);
            self.bombear_build(cx);
            self.bombear_mcp(cx);
            self.pump_environment(cx);
            self.pump_disk_changes(cx);
            self.pump_debugging(cx);
            self.bombear_audio(cx);
            self.bombear_ia(cx);
            self.pump_doctest(cx);
            self.pump_dataset_columns(cx);
            self.pump_team_lints(cx);
            self.pump_data_explorer(cx);
        }
        if self.chat.recording_clock.is_event(event).is_some() && self.chat.audio_gravando {
            self.bombear_audio(cx);
            self.chat.recording_clock = cx.start_timeout(1.0);
        }
        if self.chat.busy_clock.is_event(event).is_some() && self.chat.busy {
            self.show_live_status(cx);
            self.chat.busy_clock = cx.start_timeout(1.0);
        }
        self.auto_save_event(cx, event);
        self.recovery_tick(cx, event);
        if self.build_clock.is_event(event).is_some() {
            if let Some(status) = self.build.status_line_now() {
                self.status = Some(status);
            }
            self.draw_build(cx);
            self.draw_build_run(cx);
            if self.build.needs_tick() {
                self.build_clock = cx.start_timeout(0.1);
            }
        }
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.pull_panel(cx, event);
        // The mouse passing over changes no text, caret or project (#535).
        if matches!(event, Event::MouseMove(_)) && !self.mouse_down {
            self.serve_hover(cx);
            self.bombear(cx);
            return;
        }
        self.follow_editor_focus(cx);
        self.follow_diff_review(cx);
        self.bombear(cx);
        self.remake_editor_view(cx);
        if self.host.center().is_text() {
            self.colher_do_editor(cx);
            self.sincronizar_minimap(cx);
            self.escrever_rodape_do_editor(cx);
        }
        if let Some(pouso) = self.pouso_pendente {
            let area = self.with_code_view(|cv| cv.editor.area());
            if area.is_some_and(|a| a != Area::Empty) {
                self.pouso_pendente = None;
                self.pousar_cursor(cx, &pouso);
                self.reveal_after_landing = 3;
                cx.new_next_frame();
            } else {
                // Redraw if code editor area is empty so landing executes next frame.
                cx.redraw_all();
            }
        }
        // A landing on a tab opened this frame happens before the editor is
        // laid out, so its reveal scrolls nothing: reveal again once drawn.
        if self.reveal_after_landing > 0 && matches!(event, Event::NextFrame(_) | Event::Draw(_)) {
            self.reveal_after_landing -= 1;
            let view = self.code_view();
            if let Some(mut cv) = view.borrow_mut::<makepad_code_editor::code_view::CodeView>() {
                cv.editor.reveal_cursor(cx);
            }
            view.redraw(cx);
            self.escrever_rodape_do_editor(cx);
            if self.reveal_after_landing > 0 {
                cx.new_next_frame();
            }
        }
        // Persist dock layout changes when modified.
        self.gravar_arranjo_se_mudou(cx);
        self.lsp_process_diagnostics(cx);
        self.lsp_apply_hints(cx);
    }
}
