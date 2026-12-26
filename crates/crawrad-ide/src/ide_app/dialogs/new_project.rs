//! New Project and the creation progress — the two windows of one gesture; the
//! draw/handle pair of each dialog lives together (who changes one changes both).

use super::super::*;
use crawrad_project::workspace::{install_folder, location_phrase};
use crawrad_project::workspace_edit::WorkspaceStep as Step;
use crawrad_project::{
    creation, custom_templates, frameworks, installed_templates, project_template, workspace,
};
use crawrad_runtime_makepad::card::CrawradFormCardWidgetRefExt;
use crawrad_runtime_makepad::check_list::CrawradCheckListBoxWidgetRefExt;
use crawrad_runtime_makepad::chips::CrawradChipsWidgetRefExt;
use crawrad_runtime_makepad::drive;
use crawrad_runtime_makepad::list::CrawradListBoxWidgetRefExt;
use makepad_code_editor::combo_view::ComboViewWidgetRefExt;
use makepad_code_editor::custom_templates_view::{
    CustomTemplatesAction, CustomTemplatesViewWidgetRefExt,
};
use makepad_code_editor::options_wizard_view::*;
use std::path::PathBuf;

pub const NP_TITULO: &str = "New Project";
pub const NP_ESCOLHER: &str = "Create Project";
pub const ITEMS_CANCEL: &str = "Cancel";

pub use crawrad_project::project_template::NewProjectDraft as NovoProjetoDados;

pub use crawrad_project::project_template::TEMPLATES;

#[note("ide-app-dialogs-new-project-np-id")]
fn np_id(name: String) -> [LiveId; 1] {
    [LiveId::from_str(&name)]
}

const OPTION_CHECKS: [&str; 4] = [
    "np_opt_example",
    "np_opt_livereload",
    "np_opt_menu",
    "np_opt_tracing",
];

impl IdeApp {
    #[note("ide-app-dialogs-new-project-ideapp-open-new-project")]
    pub(in super::super) fn open_new_project(&mut self, cx: &mut Cx, add_to: Option<PathBuf>) {
        if self.criando.is_some() {
            self.status = Some(CRIANDO_JA.into());
            self.sincronizar(cx);
            return;
        }

        let pasta = add_to.clone().or_else(|| {
            workspace::initial_project_parent(self.welcome.first().map(PathBuf::as_path))
        });
        let favs = ["gui_app", "multiwindow_app"]
            .into_iter()
            .filter_map(project_template::template_index)
            .collect();

        self.novo_projeto = Some(NovoProjetoDados {
            categoria_filtro: project_template::TemplateCategory::Desktop.row(),
            template_selecionado: project_template::template_index("gui_app").unwrap_or(0),
            busca: String::new(),
            framework: crawrad_codegen::AlvoGerador::Makepad,
            nome: "my_app".to_string(),
            pasta,
            git_init: true,
            favoritos: favs,
            opt_example: false,
            opt_livereload: false,
            opt_menu: false,
            opt_tracing: false,
            fonte_templates: 0,
            add_to,
            folder_refusal: None,
            custom: None,
            wizard: None,
            answers: Default::default(),
        });
        (self.novo_projeto.iter_mut()).for_each(NovoProjetoDados::refresh_folder_refusal);
        self.np_recusa = None;
        self.refresh(cx);
    }

    #[note("ide-app-dialogs-new-project-ideapp-open-dialog-spec")]
    pub(crate) fn open_dialog_spec(&self) -> Option<crawrad_mcp::dialogs::DialogSpec> {
        // the open dialog is the one whose root its draw made visible
        let shown = |d: &crawrad_mcp::dialogs::DialogSpec| {
            self.ui.widget(&[LiveId::from_str(d.root[0])]).visible()
        };
        crawrad_mcp::dialogs::all().into_iter().find(shown)
    }

    #[note("ide-app-dialogs-new-project-ideapp-operate-dialog")]
    pub(crate) fn operate_dialog(
        &mut self,
        cx: &mut Cx,
        spec: &crawrad_mcp::dialogs::DialogSpec,
        op: &crawrad_mcp::dialog_tool::DialogOp,
    ) -> crawrad_mcp::run_tool::Answer {
        use crawrad_mcp::dialog_tool::DialogOp;
        let root = self.ui.widget(&spec.root.map(LiveId::from_str));
        let path = [LiveId::from_str(op.control())];
        let driven = match op {
            DialogOp::Press { .. } => drive::press(cx, &root, &path),
            DialogOp::Toggle { .. } => drive::toggle(cx, &root, &path),
            DialogOp::SetText { value, .. } => drive::type_text(cx, &root, &path, value),
            DialogOp::SetChecked { value, .. } => drive::set_checked(cx, &root, &path, *value),
            DialogOp::Click { .. } => drive::click_card(cx, &root, &path),
            // A house combo finds the item in itself; `drive` picks in
            // Makepad's. Taking it in the control is not enough: a
            // reader's click reaches what it changes through the body's
            // action, and an agent's call does not.
            DialogOp::Pick { label, .. } => {
                let combo = root.combo_view(&path);
                let list = makepad_code_editor::model_effort_view::place_of_combo(path[0]);
                match (combo.place_of(label), list) {
                    (Some(at), Some(list)) => {
                        combo.take(cx, at);
                        self.apply_combo_choice(cx, list, at);
                        Ok(())
                    }
                    (Some(at), None) => {
                        combo.take(cx, at);
                        Ok(())
                    }
                    (None, _) if !combo.items().is_empty() => Err("unknown-item"),
                    (None, _) => drive::pick(cx, &root, &path, label),
                }
            }
        };
        self.sincronizar(cx);
        crawrad_mcp::dialog_tool::done(op, spec.name, driven)
    }

    /// Esc on an open dialog presses its Cancel button, or its Close when it has none.
    pub(crate) fn press_dialog_cancel(&mut self, cx: &mut Cx) {
        let spec = self.open_dialog_spec();
        if let Some((spec, name)) = spec.and_then(|s| Some((s, s.cancel_control()?))) {
            let root = self.ui.widget(&spec.root.map(LiveId::from_str));
            let _ = drive::press(cx, &root, &[LiveId::from_str(name)]);
            self.sincronizar(cx);
        }
    }

    #[note("ide-app-dialogs-new-project-ideapp-dialog-json")]
    pub(crate) fn dialog_json(&self, cx: &Cx) -> serde_json::Value {
        use crawrad_mcp::dialogs::{ControlKind, ControlState};
        let Some(spec) = self.open_dialog_spec() else {
            return serde_json::json!({ "open": null });
        };
        let root = self.ui.widget(&spec.root.map(LiveId::from_str));
        let fw = drive::list_rows(cx, &root, "np_fw_list");
        // New Project's categories, always on screen
        let cats = (spec.name == "new_project").then(|| drive::list_rows(cx, &root, "np_cat_list"));
        // the Options page tree, or New Project's palette ListBox if on screen
        let listed = spec.name == "new_project" && root.view(id!(np_fw_section)).visible();
        // resolved now: a rect read while drawing is not final yet
        let own = (spec.name == crawrad_mcp::dialogs::OPTIONS.name).then(|| {
            let rows = self.dialog_rows.iter();
            rows.map(|(t, a)| (t.clone(), a.rect(cx)))
                .collect::<Vec<_>>()
        });
        // the Build dialog's palette Chips: each chip, then its `×` as "× <name>"
        let chips = (spec.name == "build").then(|| {
            root.widget(id!(bld_chips))
                .as_crawrad_chips()
                .drawn_chips(cx)
        });
        // the Build dialog's palette CheckListBox: each target's row
        let targets = (spec.name == "build").then(|| {
            root.widget(id!(bld_targets))
                .as_crawrad_check_list_box()
                .drawn_rows(cx)
        });
        let chips = chips.unwrap_or_default().into_iter().flat_map(|(t, c, x)| {
            std::iter::once((t.clone(), c)).chain(x.map(|x| (format!("× {t}"), x)))
        });
        let rows: Vec<_> = own
            .unwrap_or_default()
            .into_iter()
            .chain(cats.unwrap_or_default())
            .chain(fw.into_iter().filter(|_| listed))
            .chain(targets.unwrap_or_default())
            .chain(chips)
            .map(|(t, r)| (t, xywh(r)))
            .collect();
        crawrad_mcp::dialogs::describe(&spec, &rows, |c| {
            let id = [LiveId::from_str(&c.name)];
            let w = root.widget(&id);
            let r = w.area().rect(cx);
            let label = c
                .text_of
                .as_ref()
                .map(|l| root.label(&[LiveId::from_str(l)]).text());
            let checked = (c.kind == ControlKind::Check).then(|| root.check_box(&id).active(cx));
            // A house combo keeps what it offers in itself, and an agent
            // reads it exactly as it read the drop-down it replaced.
            let own = root.combo_view(&id);
            let mine = own.items();
            let text = label
                .filter(|_| mine.is_empty())
                .or_else(|| (!mine.is_empty()).then(|| own.shown()))
                .or_else(|| drive::drop_text(&w))
                .unwrap_or_else(|| w.text());
            ControlState {
                items: if mine.is_empty() {
                    drive::drop_items(&w)
                } else {
                    mine
                },
                text,
                rect: xywh(r),
                visible: w.visible(),
                checked,
            }
        })
    }

    #[note("ide-app-dialogs-new-project-ideapp-workspace-command")]
    pub(in super::super) fn workspace_command(
        &mut self,
        cx: &mut Cx,
        c: crawrad_actions::FileEffect,
    ) {
        let pick = || rfd::FileDialog::new().pick_folder();
        match crawrad_project::workspace_edit::run(self.raiz().as_deref(), c, pick) {
            Step::OpenProject(p) => self.open_created_project(cx, &p),
            Step::AskInDialog(root) => self.open_new_project(cx, Some(root)),
            Step::Say(s) => self.status = Some(s).filter(|s| !s.is_empty()),
        }
        self.sincronizar(cx);
    }

    #[note("ide-app-dialogs-new-project-ideapp-draw-new-project")]
    pub(in super::super) fn draw_new_project(&mut self, cx: &mut Cx) {
        let aberto = self.novo_projeto.is_some();
        self.show_veil(cx, id!(newproject_dialog), aberto);
        let Some(dados) = self.novo_projeto.clone() else {
            return;
        };
        let dlg = self.ui.view(id!(newproject_dialog.dlg));
        let title = dados.add_to.as_ref().map_or(NP_TITULO, |_| "Add Project");
        dlg.label(id!(np_title)).set_text(cx, title);
        dlg.button(id!(np_escolher)).set_text(cx, NP_ESCOLHER);
        dlg.button(id!(np_cancel)).set_text(cx, ITEMS_CANCEL);

        // Title Bar: Search
        let campo_busca = dlg.text_input(id!(np_busca));
        campo_busca.apply_over(cx, live! { empty_text: ("Search templates...") });
        if campo_busca.text() != dados.busca {
            campo_busca.set_text(cx, &dados.busca);
        }

        // Column 1: the categories, the palette ListBox with each count
        let is_custom = dados.fonte_templates == 1;
        let in_wizard = dados.wizard.is_some();
        dlg.view(id!(np_cat_col)).set_visible(cx, !in_wizard);
        let cats = dlg.widget(id!(np_cat_list)).as_crawrad_list_box();
        let custom_now = dados.custom.as_ref().filter(|_| is_custom);
        let (names, counts, at) = custom_templates::category_column(
            custom_now,
            dados.favoritos.len(),
            dados.categoria_filtro,
        );
        cats.set_items(cx, &names);
        cats.set_details(cx, &counts);
        cats.set_selected(cx, Some(at));

        // Column 2: Template Cards, Custom Templates, or Options Wizard
        dlg.view(id!(np_templates_scroll))
            .set_visible(cx, !is_custom && !in_wizard);
        dlg.widget(id!(np_custom)).set_visible(cx, is_custom);
        dlg.widget(id!(np_wizard)).set_visible(cx, in_wizard);
        dlg.button(id!(np_back)).set_visible(cx, in_wizard);
        if let Some(wiz) = &dados.wizard {
            dlg.options_wizard_view(id!(np_wizard))
                .set_view(cx, wiz.view().into_parts());
        }

        let q = dados.busca.trim().to_lowercase();

        for (idx, def) in TEMPLATES.iter().enumerate() {
            let part = |name: &str| np_id(format!("np_c{idx}_{name}"));
            let card_id = np_id(format!("np_card_{idx}"));
            let (icon_id, title_id, fav_id) = (part("icon"), part("title"), part("fav"));
            let (desc_id, plat_id) = (part("desc"), part("plat"));
            let visivel = project_template::template_matches(
                idx,
                def,
                dados.categoria_filtro,
                &dados.favoritos,
                &q,
            );
            dlg.widget(&card_id).set_visible(cx, visivel);
            dlg.label(&title_id).set_text(cx, def.name);

            if visivel {
                let is_sel = idx == dados.template_selecionado;
                let (cor_card, cor_borda) = if is_sel {
                    (
                        vec4(0.125, 0.173, 0.259, 1.0),
                        vec4(0.871, 0.353, 0.169, 1.0),
                    )
                } else {
                    (
                        vec4(0.094, 0.133, 0.196, 1.0),
                        vec4(0.137, 0.184, 0.259, 1.0),
                    )
                };
                let card = dlg.widget(&card_id).as_crawrad_form_card();
                card.set_colors(cx, cor_card, cor_borda);

                dlg.label(&icon_id).set_text(cx, def.icon);
                let is_fav = dados.favoritos.contains(&idx);
                dlg.button(&fav_id)
                    .set_text(cx, if is_fav { "★" } else { "☆" });
                dlg.label(&desc_id).set_text(cx, def.subtitle);
                dlg.label(&plat_id).set_text(cx, def.platforms_badge);
            }
        }

        // Column 3: Details Panel
        let nome_exibicao = project_template::name_or_default(&dados.nome);
        let found = dados.search_finds();
        dlg.view(id!(np_det_scroll))
            .set_visible(cx, !is_custom && found);
        dlg.view(id!(np_none)).set_visible(cx, !found);
        if is_custom {
            if let Some(custom) = &dados.custom {
                dlg.custom_templates_view(id!(np_custom))
                    .set_view(cx, custom.parts(&nome_exibicao));
            }
        } else {
            dlg.view(id!(np_plat_block)).set_visible(cx, true);
            dlg.view(id!(np_opts_block)).set_visible(cx, true);
            let tpl = &TEMPLATES[dados.template_selecionado.min(TEMPLATES.len() - 1)];
            dlg.label(id!(np_det_icon)).set_text(cx, tpl.icon);
            dlg.label(id!(np_det_title)).set_text(cx, tpl.name);
            let is_tpl_fav = dados.favoritos.contains(&dados.template_selecionado);
            dlg.label(id!(np_det_star))
                .set_text(cx, if is_tpl_fav { "★" } else { "☆" });
            dlg.label(id!(np_det_sub)).set_text(cx, tpl.subtitle);
            dlg.label(id!(np_det_desc)).set_text(cx, tpl.description);
            dlg.label(id!(np_det_plat))
                .set_text(cx, tpl.platforms_detail);

            let with_fw = tpl.supports_framework;
            let chosen = frameworks::of(dados.framework);
            let (fw_name, fw_dep) = (chosen.name, chosen.crate_dep);
            dlg.view(id!(np_fw_section)).set_visible(cx, with_fw);
            dlg.view(id!(np_fw_none)).set_visible(cx, !with_fw);
            dlg.label(id!(np_fw_none_text))
                .set_text(cx, project_template::no_framework_note(tpl));
            // The palette's own ListBox lists the catalogue
            let lb = dlg.widget(id!(np_fw_list)).as_crawrad_list_box();
            dlg.widget(id!(np_fw_list)).set_visible(cx, with_fw);
            lb.set_items(cx, &frameworks::list_names());
            lb.set_selected(cx, frameworks::index_of(dados.framework));
            let h = 26.0 * frameworks::CATALOGUE.len() as f64;
            dlg.widget(id!(np_fw_list))
                .apply_over(cx, live! { height: (h) });
            dlg.label(id!(np_fw_det_summary))
                .set_text(cx, chosen.summary);
            dlg.label(id!(np_fw_det_platforms))
                .set_text(cx, chosen.platforms);
            let crates = crawrad_project::pinned_source::detail(chosen.crate_dep);
            dlg.label(id!(np_fw_det_crate)).set_text(cx, &crates);
            if with_fw {
                dlg.label(id!(np_det_sub))
                    .set_text(cx, &tpl.subtitle.replace("Makepad", fw_name));
                dlg.label(id!(np_det_desc))
                    .set_text(cx, &tpl.description.replace("Makepad", fw_name));
                dlg.button(id!(np_escolher))
                    .set_text(cx, &format!("Create {fw_name} project"));
            }
            // live-reload is Makepad's own
            dlg.check_box(id!(np_opt_livereload)).set_visible(
                cx,
                with_fw && dados.framework == crawrad_codegen::AlvoGerador::Makepad,
            );

            let tree = project_template::structure_preview_with_framework(
                tpl,
                &nome_exibicao,
                dados.add_to.as_deref(),
                with_fw.then_some(fw_dep),
            );
            dlg.label(id!(np_det_tree)).set_text(cx, &tree);

            for (id, on) in OPTION_CHECKS.into_iter().zip(dados.option_flags()) {
                dlg.check_box(&np_id(id.into())).set_active(cx, on);
            }
        }

        // Bottom Configuration Panel
        let campo_nome = dlg.text_input(id!(np_nome));
        campo_nome.apply_over(cx, live! { empty_text: ("my_app") });
        if campo_nome.text() != dados.nome {
            campo_nome.set_text(cx, &dados.nome);
        }

        let pasta_str =
            (dados.pasta.as_deref()).map_or_else(String::new, |p| p.display().to_string());
        let campo_loc = dlg.text_input(id!(np_loc));
        if campo_loc.text() != pasta_str {
            campo_loc.set_text(cx, &pasta_str);
        }

        // Inside a repository no new one is made: the box says so (#368).
        let in_repo = (dados.pasta.as_deref()).is_some_and(workspace::inside_git_repository);
        let git_box = dlg.check_box(id!(np_git_init));
        git_box.set_active(cx, dados.git_init && !in_repo);
        git_box.set_text(workspace::git_box_label(in_repo));

        dlg.button(id!(np_tpl_source)).set_text(
            cx,
            custom_templates::source_button_label(dados.fonte_templates),
        );

        if let Some(label) = dados.primary_label() {
            dlg.button(id!(np_escolher)).set_text(cx, &label);
        }

        // Validation and refusal
        let recusa = workspace::refusal_typed_name(&nome_exibicao);
        let frase = location_phrase(
            recusa.as_deref(),
            self.np_recusa.as_deref(),
            dados.folder_refusal.as_deref(),
            dados.pasta.as_deref(),
            &nome_exibicao,
        );
        dlg.label(id!(np_recusa)).set_text(cx, &frase);
        Self::habilitar(
            cx,
            &dlg.widget(id!(np_escolher)),
            recusa.is_none() && dados.folder_refusal.is_none() && found,
        );
    }

    #[note("ide-app-dialogs-new-project-ideapp-atender-novo-projeto")]
    pub(in super::super) fn atender_novo_projeto(&mut self, cx: &mut Cx, actions: &Actions) {
        let Some(mut dados) = self.novo_projeto.clone() else {
            return;
        };
        let dlg = self.ui.view(id!(newproject_dialog.dlg));
        let mut mudou = false;

        // Close via [X] in title bar
        if dlg.button(id!(np_close)).clicked(actions) {
            self.novo_projeto = None;
            self.refresh(cx);
            return;
        }

        // Search
        if let Some(t) = dlg.text_input(id!(np_busca)).changed(actions) {
            if let Some(i) = project_template::template_for_search(dados.template_selecionado, &t)
                && i != dados.template_selecionado
            {
                dados.select_template(i);
            }
            dados.busca = t;
            mudou = true;
        }

        // a category row of the palette ListBox
        let picked = dlg
            .widget(id!(np_cat_list))
            .as_crawrad_list_box()
            .selected(actions);
        if let Some(i) = picked {
            // a search ignores the category: choosing one leaves the search
            dados.busca.clear();
            let custom = dados.custom.as_mut().filter(|_| dados.fonte_templates == 1);
            custom_templates::pick_category(custom, &mut dados.categoria_filtro, i);
            mudou = true;
        }

        // Favorite stars on cards
        for i in 0..TEMPLATES.len() {
            if dlg.button(&np_id(format!("np_c{i}_fav"))).clicked(actions) {
                if dados.favoritos.contains(&i) {
                    dados.favoritos.remove(&i);
                } else {
                    dados.favoritos.insert(i);
                }
                mudou = true;
            }
        }

        // a template card's click (the palette's Card)
        for i in 0..TEMPLATES.len() {
            let id = np_id(format!("np_card_{i}"));
            if dlg.widget(&id).as_crawrad_form_card().clicked(actions)
                && dados.template_selecionado != i
            {
                dados.select_template(i);
                mudou = true;
            }
        }

        // A row of the palette ListBox; a planned entry is not selectable
        let picked = dlg
            .widget(id!(np_fw_list))
            .as_crawrad_list_box()
            .selected(actions);
        if let Some(fw) = picked.and_then(|i| frameworks::CATALOGUE.get(i)?.target) {
            mudou |= dados.framework != fw;
            dados.framework = fw;
        }

        // Template option checkboxes
        for (id, flag) in OPTION_CHECKS.into_iter().zip(dados.option_flags_mut()) {
            if let Some(v) = dlg.check_box(&np_id(id.into())).changed(actions) {
                (*flag, mudou) = (v, true);
            }
        }

        // Name
        if let Some(t) = dlg.text_input(id!(np_nome)).changed(actions) {
            dados.nome = t;
            self.np_recusa = None;
            dados.refresh_folder_refusal();
            mudou = true;
        }

        // Manual location
        if let Some(t) = dlg.text_input(id!(np_loc)).changed(actions) {
            let path = (!t.trim().is_empty()).then(|| PathBuf::from(t.trim()));
            // SAY IT WHILE IT IS BEING TYPED. Editing the path to a protected
            // place used to be answered on `Create` and not before, so the label
            // promised "Will create project `x` inside `C:\Windows\System32`"
            // right up to the moment it could not. Asked here and not in the
            // draw, because `changed` fires once per edit and the answer costs
            // one directory created and removed.
            dados.pasta = path;
            dados.refresh_folder_refusal();
            mudou = true;
        }

        // Browse folder
        if dlg.button(id!(np_browse)).clicked(actions)
            && let Some(pasta) = rfd::FileDialog::new()
                .set_title("Select Project Location")
                .pick_folder()
        {
            dados.pasta = Some(pasta);
            dados.refresh_folder_refusal();
            mudou = true;
        }

        // Git init
        if let Some(v) = dlg.check_box(id!(np_git_init)).changed(actions) {
            dados.git_init = v;
            mudou = true;
        }

        // Template source switch
        if dlg.button(id!(np_tpl_source)).clicked(actions) {
            dados.fonte_templates = (dados.fonte_templates + 1) % 2;
            if dados.fonte_templates == 1 {
                dados.categoria_filtro = project_template::TemplateCategory::Examples.row();
                dados.select_template(
                    project_template::template_index("custom_template").unwrap_or(0),
                );
                if dados.custom.is_none() {
                    dados.custom = installed_templates::default_store()
                        .map(custom_templates::CustomTemplates::open);
                }
            } else {
                dados.categoria_filtro = project_template::TemplateCategory::Desktop.row();
                dados.select_template(project_template::template_index("gui_app").unwrap_or(0));
            }
            mudou = true;
        }

        if dados.fonte_templates == 1
            && let Some(custom) = dados.custom.as_mut()
        {
            let act = dlg.custom_templates_view(id!(np_custom)).action(actions);
            mudou |= act != CustomTemplatesAction::None;
            match act {
                CustomTemplatesAction::None => {}
                CustomTemplatesAction::Select(i) => custom.select(i),
                CustomTemplatesAction::Remove(i) => custom.noting(|c| c.remove(i)),
                CustomTemplatesAction::Install(s) => custom.noting(|c| c.install_from(s)),
                CustomTemplatesAction::Answer(i, t) => custom.answer(i, t),
                CustomTemplatesAction::RefreshGallery => custom.noting(|c| c.refresh_gallery()),
                CustomTemplatesAction::InstallFromGallery(i) => {
                    custom.noting(|c| c.install_from_gallery(i))
                }
                CustomTemplatesAction::SaveFromProject => {
                    if self.raiz().is_some() {
                        self.novo_projeto = None;
                        return self.open_save_template(cx);
                    }
                    custom.set_refusal("Open a project first.");
                }
            }
        }

        mudou |= match dlg.options_wizard_view(id!(np_wizard)).action(actions) {
            OptionsWizardAction::Go(i) => dados.wizard_go(i),
            OptionsWizardAction::Choose(i) => dados.wizard_choose(i),
            OptionsWizardAction::None => false,
        };
        if dlg.button(id!(np_back)).clicked(actions) {
            dados.press_back();
            mudou = true;
        }

        // Cancel
        if dlg.button(id!(np_cancel)).clicked(actions) {
            self.novo_projeto = None;
            self.refresh(cx);
            return;
        }

        // Create Project, or the wizard's next step
        let pelo_enter = dlg.text_input(id!(np_nome)).returned(actions).is_some();
        if dlg.button(id!(np_escolher)).clicked(actions) || pelo_enter {
            let free = dados.folder_refusal.is_none();
            if !dados.search_finds() {
                return;
            }
            if dados.press_primary() == project_template::Primary::Create && free {
                return self.execute_project_creation(cx, &dados);
            }
            mudou = true;
        }

        if mudou {
            self.novo_projeto = Some(dados);
            self.refresh(cx);
        }
    }

    #[note("ide-app-dialogs-new-project-ideapp-execute-project-creation")]
    pub(in super::super) fn execute_project_creation(
        &mut self,
        cx: &mut Cx,
        dados: &NovoProjetoDados,
    ) {
        let nome = project_template::name_or_default(&dados.nome);
        if let Some(frase) = workspace::refusal_typed_name(&nome) {
            self.np_recusa = Some(frase);
            self.refresh(cx);
            return;
        }

        // `Create` creates. A folder that does not exist yet is made here; it used
        // to fall through to a file picker, so editing the drive letter of the
        // default location turned Create into a folder chooser with nothing said
        // about why. Choosing is what the folder button beside the field is for.
        let Some(pasta) = dados.pasta.clone() else {
            self.np_recusa = Some(crawrad_project::templates::NP_SEM_PASTA.into());
            self.refresh(cx);
            return;
        };
        if let Err(refusal) = workspace::make_project_parent(&pasta, install_folder().as_deref()) {
            self.np_recusa = Some(refusal.phrase);
            self.refresh(cx);
            return;
        }

        if dados.fonte_templates == 1 {
            match custom_templates::CustomTemplates::create_from(
                dados.custom.as_ref(),
                &pasta,
                &nome,
            ) {
                Ok(root) => {
                    self.novo_projeto = None;
                    self.open_created_project(cx, &root);
                }
                Err(e) => {
                    self.np_recusa = Some(e);
                    self.refresh(cx);
                }
            }
            return;
        }

        crawrad_project::generator::set_active_target(dados.framework);

        let Some(tpl) = TEMPLATES.get(dados.template_selecionado) else {
            self.np_recusa = Some(NP_SEM_MODELO.into());
            self.sincronizar(cx);
            return;
        };
        let tipo = tpl.base_type;

        let (tx, rx) = std::sync::mpsc::channel();
        let raiz = pasta.join(&nome);
        let job = dados.template_job(tpl.id, &pasta, &nome);

        self.creation_tasks.spawn("new-project", move |reporter| {
            let relatar = |p: creation::CreationStep| {
                let _ = tx.send(creation::CreationProgress::Running(p));
                crawrad_os::tasks::wake();
            };
            let veredito = creation::create_from_template(job, relatar);
            let _ = tx.send(creation::CreationProgress::Done(veredito));
            crawrad_os::tasks::wake();
            reporter.done(());
        });

        self.novo_projeto = None;
        self.criando = Some(creation::Creation {
            rx,
            project_type: tipo,
            root: raiz,
            plan: Vec::new(),
            completed: 0,
            current: None,
            since: std::time::Instant::now(),
            outcome: None,
            show: true,
        });
        self.status = Some(format!("creating {} project with cargo…", tipo.label()));
        self.refresh(cx);
    }

    #[note("ide-app-dialogs-new-project-ideapp-bombear-criacao")]
    pub(in super::super) fn bombear_criacao(&mut self, cx: &mut Cx) {
        let _ = self.creation_tasks.drain();
        let Some(c) = self.criando.as_mut() else {
            return;
        };
        let mut acabou = None;
        while let Ok(a) = c.rx.try_recv() {
            match a {
                creation::CreationProgress::Running(p) => c.advance(p),
                creation::CreationProgress::Done(v) => acabou = Some(v),
            }
        }
        if let Some(veredito) = acabou {
            let raiz = c.root.clone();
            let desfecho = creation::creation_outcome(&raiz, veredito, Ok(()));
            if let Some(abrir) = desfecho.root_to_open().map(std::path::Path::to_path_buf) {
                self.open_created_project(cx, &abrir);
            }
            if let Some(frase) = desfecho.phrase() {
                self.status = Some(frase.to_string());
            }
            let fica = self.criando.as_mut().is_some_and(|c| c.settle(desfecho));
            if !fica {
                self.criando = None;
            }
        }
        self.refresh(cx);
    }

    #[note("ide-app-dialogs-new-project-ideapp-open-created-project")]
    pub fn open_created_project(&mut self, cx: &mut Cx, raiz: &std::path::Path) {
        let (registry, notice) = crawrad_project::installed::open_project(raiz);
        self.designer.registry = Some(registry);
        self.close_current_project(cx);
        self.lsp_leaves_for(raiz);
        match workspace::documents_in(raiz).into_iter().next() {
            Some(d) => {
                self.abrir_formulario(cx, &d);
                self.show_center(cx, self.centro_das_abas());
            }
            None => {
                // No form in it: the form open before must not stay the document.
                self.host.set_doc(None);
                match workspace::project_entry(raiz) {
                    Some(p) if workspace::is_flow(&p) => self.open_flow(cx, &p),
                    Some(entry) => {
                        self.host.set_active_file(Some(entry.clone()));
                        self.abrir_no_editor(cx, entry);
                    }
                    None => self.host.set_active_file(None), // never the folder
                }
                self.status = Some(format!("{} is ready", raiz.display()));
            }
        }
        self.status = crawrad_project::installed::with_notice(self.status.take(), notice);
        self.restore_desktop(cx, raiz, false);
        let instance = std::env::var("CRAWRAD_INSTANCE").unwrap_or_else(|_| "default".to_string());
        crate::ide_app::mcp_host::sync_workspace_mcp_config(raiz, &instance);
        self.refresh_notes(cx);
        self.refresh_source_control(cx);
        self.redraw_panel_list(cx, Panel::Explorer, id!(explorer_body.explorer_list));
    }

    #[note("ide-app-dialogs-new-project-ideapp-draw-creation")]
    pub(in super::super) fn draw_creation(&mut self, cx: &mut Cx) {
        let aberto = self.criando.as_ref().is_some_and(|c| c.show);
        self.show_veil(cx, id!(creating_dialog), aberto);
        let Some(c) = self.criando.as_ref() else {
            return;
        };
        if !c.show {
            return;
        }
        let onde = c.root.display().to_string();
        let passo = c.phrase();
        let tempo = format!("{:.0}s", c.since.elapsed().as_secs_f32());
        let desfecho = c
            .outcome
            .as_ref()
            .and_then(creation::Outcome::on_screen)
            .map(|(frase, _)| frase)
            .unwrap_or_default();
        let dlg = self.ui.view(id!(creating_dialog.dlg));
        dlg.label(id!(cr_onde)).set_text(cx, &onde);
        dlg.label(id!(cr_passo)).set_text(cx, &passo);
        dlg.label(id!(cr_tempo)).set_text(cx, &tempo);
        dlg.label(id!(cr_desfecho)).set_text(cx, &desfecho);
    }

    #[note("ide-app-dialogs-new-project-ideapp-atender-criacao")]
    pub(in super::super) fn atender_criacao(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.criando.is_none() {
            return;
        }
        if self
            .ui
            .view(id!(creating_dialog.dlg))
            .button(id!(cr_fechar))
            .clicked(actions)
        {
            let terminou = self.criando.as_ref().is_some_and(|c| c.outcome.is_some());
            if terminou {
                self.criando = None;
            } else if let Some(c) = self.criando.as_mut() {
                c.show = false;
            }
            self.refresh(cx);
        }
    }
}

use crawrad_note::note;
