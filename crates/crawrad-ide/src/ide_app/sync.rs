//! The sync of the window with the state: `sincronizar`, the minimap, the centre's tabs and view.
//! Cut out of `ide_app.rs` as a pure move, as `chat.rs` and `build.rs` were.

use super::*;
use crawrad_note::note;

impl IdeApp {
    #[note("ide-app-sync-ideapp-refresh")]
    pub(crate) fn refresh(&mut self, cx: &mut Cx) {
        self.sincronizar(cx);
        cx.redraw_all();
    }

    /// With nothing selected on a form, the form itself is the selection, as on the
    /// classic designer: the Object Inspector always shows something. Projects without a
    /// form have no document here and keep their empty Inspector.
    fn select_form_when_empty(&mut self) {
        let Some(d) = self.host.doc_mut() else {
            return;
        };
        if !d.selection().is_empty() {
            return;
        }
        let root = d.ir().root.clone();
        d.select_one(&root);
        self.selection_to_canvas();
    }

    /// The document's selection, handed to the canvas that draws the handles.
    pub(crate) fn selection_to_canvas(&self) {
        if let Some(mut c) = self.canvas().borrow_mut::<DesignCanvas>()
            && let Some(d) = self.host.doc()
        {
            c.runtime_mut().set_selection(d.selection());
        }
    }

    #[note("ide-app-sync-ideapp-sincronizar")]
    pub(crate) fn sincronizar(&mut self, cx: &mut Cx) {
        self.disk.ensure(self.raiz());
        self.select_form_when_empty();
        let sel: Vec<NodeId> = self
            .host
            .doc()
            .map(|d| d.selection().to_vec())
            .unwrap_or_default();
        let pode_add = self.collection_selection().is_some();
        let botao = self
            .painel(Panel::Components)
            .widget(id!(add_item))
            .button(id!(button));
        Self::habilitar(cx, &botao, pode_add);

        let alvo = inspector::header(self.host.doc().map(|d| d.ir()), &sel);
        if alvo != self.alvo_na_tela {
            let (name, class) = alvo.split_once("  ·  ").unwrap_or((alvo.as_str(), ""));
            let picker = self.painel(Panel::Inspector).view(id!(inspector_picker));
            picker.label(id!(picker_name)).set_text(cx, name);
            picker.label(id!(picker_class)).set_text(cx, class);
            let seta = picker.view(id!(picker_arrow));
            self.paint_chrome_icon(cx, &seta, icon::Chrome::ChevronDown);
            self.alvo_na_tela = alvo;
        }
        if sel != self.selecao_na_arvore {
            self.redraw_panel_list(cx, Panel::Components, id!(structure_tree.structure_list));
            self.redraw_panel_list(cx, Panel::Inspector, id!(inspector_panel.inspector_list));
            self.selecao_na_arvore = sel.clone();
        }
        self.check_form(cx);
        self.sync_page_look(cx);
        self.check_sizes(cx);
        self.check_translations(cx);
        self.draw_pad(cx);
        self.draw_items(cx);
        self.draw_lines(cx);
        self.draw_color(cx);
        self.draw_actions(cx);
        self.draw_standard(cx);
        self.draw_imagelist(cx);
        self.draw_platform(cx);
        self.draw_quit(cx);
        self.draw_recover(cx);
        self.draw_options(cx);
        self.draw_project_options(cx);
        self.draw_new_project(cx);
        self.draw_creation(cx);
        self.draw_icons(cx);
        self.draw_memory(cx);
        self.draw_environment(cx);
        self.draw_acp_diagnostic(cx);
        self.draw_note(cx);
        self.draw_goto(cx);
        self.draw_quick_open(cx);
        self.draw_inherit_form(cx);
        self.draw_new_component(cx);
        self.draw_build(cx);
        self.draw_shrink(cx);
        self.draw_save_template(cx);
        self.draw_demos(cx);
        self.draw_permission(cx);
        self.draw_templates(cx);
        self.draw_find_replace(cx);
        self.draw_autocomplete(cx);
        self.draw_component_rename(cx);

        self.colher_do_editor(cx);
        self.sync_breakpoints(cx);
        self.sincronizar_minimap(cx);
        self.sincronizar_extensoes();
        self.follow_project_framework();
        let kind_key = (
            self.desktop_root.clone(),
            self.host.active_file().map(Into::into),
        );
        if kind_key != self.project_kind_key {
            self.follow_project_kind();
            self.project_kind_key = kind_key;
        }
        self.follow_recovery(cx);
        self.escrever_rodape_do_editor(cx);
        self.refresh_footer(cx);

        self.retitle(cx);

        // Save and Save All follow what is left to save.
        self.follow_save_buttons(cx);

        self.sync_model_button(cx);
        self.sync_run_on(cx);
        self.sincronizar_barra_do_designer(cx);
        self.sync_toolbox_empty_state(cx);
        self.sync_flow_inspector(cx);

        let end = id!(editor_tabs_bar.editor_tabs_actions);
        let end = self.painel(Panel::Design).widget(end);
        let brush = self.chrome_brush(cx);
        for (caminho, papel) in [
            (id!(btn_editor_tabs), icon::Chrome::ChevronDown),
            (id!(btn_editor_ai), icon::Chrome::Sparkle),
            (id!(btn_editor_split), icon::Chrome::SplitHorizontal),
            (id!(btn_editor_more), icon::Chrome::More),
        ] {
            let face = end.widget(caminho).view(id!(icone.glyph));
            crate::ide_app::class_icon_strip::chrome_into(cx, &face, papel, &brush);
        }
        if self.host.center().is_text() {
            self.show_beside(cx);
        }
    }

    fn sync_toolbox_empty_state(&mut self, cx: &mut Cx) {
        let no_form = self.no_form_in_project();
        let p = self.painel(Panel::Components);
        for v in [id!(toolbox_filter), id!(toolbox_palette)] {
            p.view(v).set_visible(cx, !no_form);
        }
        let how = match self.scene_is_open() {
            true => "click a piece, then click the scene",
            false => "click a component, then draw it on the form",
        };
        p.label(id!(toolbox_filter.sub)).set_text(cx, how);
        // A scene has pieces, and no structure.
        let tree = !no_form && !self.scene_is_open();
        p.view(id!(structure_tree)).set_visible(cx, tree);
        p.view(id!(structure_header))
            .set_visible(cx, tree || no_form);
        p.button(id!(structure_header.add_item))
            .set_visible(cx, !no_form);
        let empty = p.view(id!(no_form));
        empty.set_visible(cx, no_form);
        let blank = empty.view(id!(icon));
        self.paint_chrome_icon(cx, &blank, icon::Chrome::NewForm);
        let said = crawrad_project::creation::no_form_words(
            self.project_is_game,
            self.project_kind.is_some(),
        );
        for (part, text) in [id!(title), id!(body), id!(hint)].into_iter().zip(said) {
            empty.label(part).set_text(cx, text);
        }
        let add = empty.button(id!(new_form));
        add.set_visible(cx, !self.project_is_game);
    }

    #[note("ide-app-sync-ideapp-sincronizar-minimap")]
    pub fn sincronizar_minimap(&mut self, cx: &mut Cx) {
        if !self.host.center().is_text() {
            return;
        }

        let widget = self.painel(Panel::Design).widget(id!(editor_minimap));
        let shown = self.minimap_visivel && self.abas.beside().is_none();
        let Some(mut minimap) = widget.borrow_mut::<CrawradMinimap>() else {
            return;
        };
        minimap.set_visible(cx, shown);
        if shown && minimap.follow(cx, &self.code_view(), &mut self.texto_na_vista) {
            cx.redraw_all();
        }
    }

    #[note("ide-app-sync-ideapp-write-center-tabs")]
    pub(super) fn write_center_tabs(&mut self, cx: &mut Cx) {
        let centro = self.host.center();
        let design = self.painel(Panel::Design);
        let labels = [
            (id!(center_tabs_bar.tab_design), centro.design_tab_label()),
            (id!(center_tabs_bar.tab_code), "Code"),
            (id!(center_tabs_bar.tab_history), "History"),
            (id!(center_tabs_bar.tab_sizes), "Sizes"),
            (id!(center_tabs_bar.tab_translations), "Translations"),
        ];
        for (tab, label) in labels {
            design.radio_button(tab).set_text(cx, label);
        }
        let acesa = match centro {
            Center::Code => id!(center_tabs_bar.tab_code),
            Center::History => id!(center_tabs_bar.tab_history),
            Center::Sizes => id!(center_tabs_bar.tab_sizes),
            Center::Translations => id!(center_tabs_bar.tab_translations),
            _ => id!(center_tabs_bar.tab_design),
        };
        for tab_id in [
            id!(center_tabs_bar.tab_design),
            id!(center_tabs_bar.tab_code),
            id!(center_tabs_bar.tab_history),
            id!(center_tabs_bar.tab_sizes),
            id!(center_tabs_bar.tab_translations),
        ] {
            // Not `select`: it answers as a click, which came back when another
            // tab was already in front and took its place.
            let lit = tab_id == acesa && centro != Center::Welcome;
            if let Some(mut r) = self.painel(Panel::Design).radio_button(tab_id).borrow_mut() {
                match lit {
                    true => r.animator_cut(cx, id!(active.on)),
                    false => r.animator_cut(cx, id!(active.off)),
                }
                r.animator_play(cx, id!(focus.off));
            }
        }
        let design = self.painel(Panel::Design);
        design.view(id!(center_tabs_bar)).redraw(cx);
        self.redraw_editor_tabs(cx);
    }

    #[note("ide-app-sync-ideapp-show-center")]
    pub(super) fn show_center(&mut self, cx: &mut Cx, nova: source::Center) {
        self.host.set_center(nova);
        let is = |c: Center| nova == c;
        let (design_on, text_on, welcome) =
            (is(Center::Design), nova.is_text(), is(Center::Welcome));
        let shown: [(&[LiveId], bool); 13] = [
            (id!(designer_row.designer_canvas), design_on),
            (id!(designer_row.flow_container), is(Center::Flow)),
            (id!(designer_row.code_container), text_on),
            (id!(designer_row.history_container), is(Center::History)),
            (id!(designer_row.sizes_container), is(Center::Sizes)),
            (
                id!(designer_row.translations_container),
                is(Center::Translations),
            ),
            (id!(designer_row.welcome_container), welcome),
            (id!(center_tabs_bar), !welcome),
            (id!(sep_center_bottom), !welcome),
            (id!(editor_tabs_bar), text_on),
            (id!(sep_editor_tabs), text_on),
            (id!(designer_options_bar), design_on),
            (id!(sep_designer_options), design_on),
        ];
        let design = self.painel(Panel::Design);
        for (path, on) in shown {
            design.widget(path).set_visible(cx, on);
        }
        self.paint_form_check(cx);
        self.retitle(cx);
        self.sincronizar_barra_do_designer(cx);
        self.write_center_tabs(cx);
        if nova.is_text() {
            self.editavel = self.editable_file();
            let do_disco = self.texto_do_centro();
            let texto = match self.editavel.as_ref().and_then(|p| self.host.buffer(p)) {
                Some(pendente) => pendente.to_owned(),
                None => do_disco.clone(),
            };
            let review = self.review_view();
            let in_review = review.is_some();
            let shown = review.as_ref().map_or(&texto, |r| &r.text);
            self.close_caret_popups(cx);
            self.code_offer = CodeOffer::default();
            self.before_editor_text(cx, shown);
            self.show_text_with_undo(cx, self.editavel.clone().as_deref(), shown);
            self.aplicar_somente_leitura(cx);
            self.set_editor_review(cx, review.as_ref().map_or(&[][..], |r| &r.rows));
            self.encoding_na_vista = editor_footer::file_encoding(self.abas.active_file());
            self.base_na_vista = do_disco;
            self.texto_na_vista = texto.clone();
            if !in_review {
                self.apply_diagnostics_decorations(cx);
            }
            if let Some(ref arq) = self.editavel.clone() {
                self.disk.shown(arq, self.base_na_vista.clone());
                // The bar means NOT IN A COMMIT YET, so the baseline is what
                // git has -- the session's first disk read only when the file
                // is outside a repository or was never committed (#153).
                let base = (self.source_control.baseline(arq))
                    .unwrap_or_else(|| self.base_na_vista.clone());
                self.change_tracker.remember(arq, &base);
                self.update_editor_breadcrumbs(cx, arq);
                if !in_review {
                    self.lsp_notificar_abertura(arq, &texto);
                }
            }
            if !in_review {
                self.refresh_change_bars(cx);
            }
            self.show_beside(cx);
            self.sincronizar_minimap(cx);
        }
        if nova == Center::Sizes {
            self.paint_sizes(cx);
        }
        if nova == Center::Translations {
            self.paint_translations(cx);
        }
        self.update_diff_review_bar(cx);
        self.update_disk_change_bar(cx);
        self.escrever_rodape_do_editor(cx);
        cx.redraw_all();
    }

    fn sync_run_on(&mut self, cx: &mut Cx) {
        let member = self.active_member_folder();
        let btn = self.ui.button(id!(top_titlebar.btn_run_on));
        let label =
            crawrad_project::android_run::run_on_label(member.as_deref(), &self.android_run);
        btn.set_visible(cx, label.is_some());
        if label.is_some() && member != self.android_targets_member {
            self.android_targets_member = member;
            self.android_run.refresh_targets();
        }
        btn.set_text(cx, &label.unwrap_or_default());
        // Neither call redraws the bar: without this the button only shows
        // when something else repaints the title bar.
        self.ui.view(id!(top_titlebar)).redraw(cx);
    }

    fn set_bar_button_enabled(&self, cx: &mut Cx, cmd: toolbar::Command, enabled: bool) {
        // Through the whole widget: a command whose icon is a drawing has to
        // grey the drawing too, and `bar_button` hands back only the button.
        Self::habilitar_desenhado(cx, &self.bar_face(cmd), enabled);
    }

    /// Writes the window's title in the room the top bar leaves it now.
    /// The title says the project and the file in front: the flow, the form or the code.
    fn retitle(&mut self, cx: &mut Cx) {
        let front = match self.flow_in_front() {
            Some(doc) => Some(doc.path.clone()),
            None if self.center().is_text() => self.active_file_path(),
            None => self.host.active_file().map(Into::into),
        };
        let member = self.membro();
        self.title =
            crawrad_project::active_project::window_title_of(member.as_deref(), front.as_deref());
        self.fit_title(cx);
    }

    pub(super) fn fit_title(&self, cx: &mut Cx) {
        let bar = self.ui.view(id!(top_titlebar.title_container));
        let room = bar.area().rect(cx).size.x;
        let fits = crawrad_project::active_project::title_in(&self.title, room);
        let label = bar.label(id!(title_lbl));
        if label.text() != fits {
            label.set_text(cx, &fits);
            bar.redraw(cx);
        }
    }

    #[note("ide-app-sync-ideapp-follow-save-buttons")]
    pub(super) fn follow_save_buttons(&mut self, cx: &mut Cx) {
        let now = self
            .host
            .unsaved(self.editavel.as_deref(), self.host.saved_revision());
        if self.save_buttons_drawn == Some(now) {
            return;
        }
        self.save_buttons_drawn = Some(now);
        self.set_bar_button_enabled(cx, toolbar::Command::Save, now.0);
        self.set_bar_button_enabled(cx, toolbar::Command::SaveAll, now.1);
    }
}
