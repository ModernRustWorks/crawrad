//! Shell BUILD AND PROJECT: compilation, code generation, saving, and lifecycle.
//!
//! Split from `ide_app.rs` per ADR 0043.
//! This module is a part of `impl IdeApp`, preserving visibility and private fields.

use super::*;
use crawrad_note::note;
use crawrad_os::tasks::TaskEvent;
use crawrad_project::{build_progress, diagnostics_model, generator};

impl IdeApp {
    #[note("ide-app-build-ideapp-bombear")]
    pub(super) fn bombear(&mut self, cx: &mut Cx) {
        self.refresh_terminal(cx);
        self.check_build_run_cancel(cx);
        self.draw_build_run(cx);
        let canvas = self.canvas();
        let eventos = {
            let Some(mut c) = canvas.borrow_mut::<DesignCanvas>() else {
                return;
            };
            c.runtime_mut().drain_events()
        };
        if eventos.is_empty() {
            return;
        }

        let mut marquee = None;
        let mut guias = Vec::new();
        let mut ghost = None;

        for ev in eventos {
            if let RuntimeEvent::PointerDown { x, y, .. } = ev {
                self.status = None;
                if let Some(classe) = self.tool_armed.take() {
                    self.designer.start_placing(&classe, x, y);
                    continue;
                }
                if let Some(acao) = self
                    .host
                    .doc()
                    .and_then(|d| self.designer.hit_tab(d.ir(), x, y))
                {
                    self.acao_de_aba(cx, acao);
                    continue;
                }
            }
            if let RuntimeEvent::PointerDblClick { x, y } = ev {
                if let Some(id) = self
                    .host
                    .doc()
                    .and_then(|d| self.designer.hit(d.ir(), x, y))
                {
                    self.abrir_handler_do_no(cx, &id);
                }
                continue;
            }

            let sel: Vec<NodeId> = self.host.selection().to_vec();
            let Some(d) = self.host.doc() else { break };
            let out = match ev {
                RuntimeEvent::PointerDown { x, y, ctrl } => {
                    self.designer.pointer_down(d.ir(), &sel, x, y, ctrl)
                }
                RuntimeEvent::PointerMove { x, y, free } => {
                    self.designer.free = free;
                    self.designer.pointer_move(d.ir(), x, y)
                }
                RuntimeEvent::PointerUp { .. } => self.designer.pointer_up(d.ir()),
                // Handled ABOVE, with `&mut self` in hand.
                RuntimeEvent::PointerDblClick { .. } => continue,
                RuntimeEvent::Cancel => self.designer.cancel(),
            };

            if let Some(nova) = out.select
                && let Some(dm) = self.host.doc_mut()
            {
                dm.select(nova);
            }
            if let Some(tx) = out.tx {
                if let Some(dm) = self.host.doc_mut()
                    && let Err(e) = dm.apply(tx)
                {
                    self.status = Some(format!("doc: {e}"));
                }
                self.reacomodar(cx);
            }
            if let Some(place) = out.place {
                self.colocar(cx, place);
            }
            marquee = out.marquee;
            guias = out.guides;
            ghost = out.ghost;
            if out.status.is_some() {
                self.status = out.status;
            }
        }

        {
            let Some(mut c) = canvas.borrow_mut::<DesignCanvas>() else {
                return;
            };
            let rt = c.runtime_mut();
            if let Some(d) = self.host.doc() {
                if let Err(e) = rt.open(d.ir()) {
                    self.status = Some(format!("runtime: {e}"));
                }
                rt.set_selection(d.selection());
                rt.set_inherited(&d.inherited_nodes());
                rt.set_snap_ghost(ghost.and_then(|g| g.rects(d.ir())));
            }
            rt.set_marquee(marquee);
            rt.set_guides(&guias);
        }
        self.refresh(cx);
        canvas.redraw(cx);
    }

    #[note("ide-app-build-ideapp-salvar")]
    pub(super) fn salvar(&mut self, cx: &mut Cx) {
        if self.save_editor_file(cx) {
            self.reload_the_page();
            return;
        }
        if self.has_any_pending_diff_review() {
            self.save_waits_for_review();
            return;
        }
        self.save_form(cx);
        self.reload_the_page();
    }

    /// **A save, with a page already in the browser, builds again and
    /// reloads it** (#155).
    ///
    /// Only while something is being served: with no page there is nothing
    /// to reload, and a save on a desktop project must cost nothing. The
    /// sentence is added to the one the save wrote, never instead of it --
    /// the person asked to save, and that is the answer they are waiting
    /// for.
    #[note("ide-app-build-ideapp-reload-the-page")]
    fn reload_the_page(&mut self) {
        if !self.web_run.serving() {
            return;
        }
        let (Some(root), Some(member)) = (self.raiz(), self.active_member_folder()) else {
            return;
        };
        let package = generator::package_name_in(&member);
        if let Some(said) = self.web_run.rebuild(&root, &package) {
            self.status = Some(match self.status.take() {
                Some(saved) => format!("{saved} — {said}"),
                None => said,
            });
        }
    }

    #[note("ide-app-build-ideapp-save-form")]
    pub(super) fn save_form(&mut self, cx: &mut Cx) -> bool {
        let falhou = match self.save_form_file() {
            Some(Ok(p)) => {
                self.status = Some(format!("saved {}", p.display()));
                false
            }
            Some(Err(e)) => {
                self.status = Some(format!("save failed: {e}"));
                true
            }
            None => {
                self.status = Some("no file to save".into());
                return false;
            }
        };
        if !generator::should_generate_on_save(falhou, self.host.has_doc()) {
            return !falhou;
        }
        let salvo = self.status.take().unwrap_or_default();
        let antes = self.host.doc().map(|d| d.revision());
        self.gerar_projeto(cx, generator::EmptyHandlers::Remove);
        let gerado = self.status.take().unwrap_or_default();
        self.status = Some(format!("{salvo} — {gerado}"));
        if self.host.doc().map(|d| d.revision()) != antes
            && let Some(Err(_)) = self.save_form_file()
        {
            self.status = Some(format!("{salvo} — {gerado} (the unlink is not on disk)"));
        }
        if let Some(d) = self.host.doc() {
            self.host.set_saved_revision(d.revision());
        }
        self.reabrir_no_canvas(cx);
        self.redraw_panel_list(cx, Panel::Inspector, id!(inspector_panel.inspector_list));
        self.sincronizar(cx);
        true
    }

    #[note("ide-app-build-ideapp-save-form-file")]
    fn save_form_file(&mut self) -> Option<Result<std::path::PathBuf, String>> {
        let d = self.host.doc()?;
        let saved = crawrad_project::form_file::save(&d.own_ir(), self.host.active_file()?);
        if let Ok(p) = &saved {
            self.host.set_saved_revision(d.revision());
            self.host.set_active_file(Some(p.clone()));
        }
        Some(saved)
    }

    #[note("ide-app-build-ideapp-save-all")]
    pub(super) fn save_all(&mut self, cx: &mut Cx) -> bool {
        let (saved, mut failed) = self.write_editor_buffers(cx);
        let form = self.host.any_form_dirty();
        let review = form && self.has_any_pending_diff_review();
        if review {
            failed.push(format!("the form: {}", super::diff_review::REVIEW_PENDING));
        }
        let form_ok = !form || (!review && self.save_every_form(cx));
        let said = crawrad_host::document::save_all_status(saved, form, &failed, form_ok);
        self.status = Some(said);
        self.redraw_editor_tabs(cx);
        self.sincronizar(cx);
        failed.is_empty() && form_ok
    }

    /// Saves each form with unsaved work, and leaves in front the one that was.
    fn save_every_form(&mut self, cx: &mut Cx) -> bool {
        let front = self.host.front().unwrap_or(0);
        let mut ok = true;
        for i in 0..self.host.forms().len() {
            if self.host.is_form_dirty(i) {
                self.host.bring_to_front(i);
                ok &= self.save_form(cx);
            }
        }
        if self.host.front() != Some(front) && self.host.bring_to_front(front) {
            self.reabrir_no_canvas(cx);
        }
        ok
    }

    #[note("ide-app-build-ideapp-write-editor-buffers")]
    pub(super) fn write_editor_buffers(&mut self, cx: &mut Cx) -> (usize, Vec<String>) {
        let reviews = &self.diff_reviews;
        let report = self.host.save_buffers(&mut |path, text| {
            if reviews.has_pending_review(path) {
                return Err(super::diff_review::REVIEW_PENDING.into());
            }
            let bytes = super::editor_footer::file_encoding(Some(path)).to_bytes(text);
            crawrad_host::document::write_creating_folders(path, &bytes).map_err(|e| e.to_string())
        });
        for (path, outcome) in &report {
            if outcome.is_ok() {
                let text = std::fs::read_to_string(path)
                    .map(|c| c.replace("\r\n", "\n"))
                    .unwrap_or_default();
                self.disk.saved(path, text);
            }
        }
        self.update_disk_change_bar(cx);
        let mut failed = Vec::new();
        for (path, outcome) in &report {
            match outcome {
                Ok(()) => self.lsp_notificar_salvamento(path),
                Err(e) => failed.push(format!("{}: {e}", path.display())),
            }
        }
        if self
            .editavel
            .as_ref()
            .is_some_and(|f| self.host.buffer(f).is_none())
        {
            self.base_na_vista = self.texto_na_vista.clone();
            self.refresh_change_bars(cx);
        }
        (report.len() - failed.len(), failed)
    }

    #[note("ide-app-build-ideapp-reload-form-from-disk")]
    pub(super) fn reload_form_from_disk(&mut self, cx: &mut Cx) {
        let Some(caminho) = self.host.active_file().map(|p| p.to_path_buf()) else {
            self.status = Some("nothing to reload — no form open".into());
            return;
        };
        if !caminho.exists() {
            self.status = Some(format!("{} is gone from disk", caminho.display()));
            return;
        }
        if self.abrir_formulario(cx, &caminho) {
            self.status = Some(format!("reloaded from {}", caminho.display()));
        }
    }

    #[note("ide-app-build-ideapp-fechar-documento")]
    pub(super) fn fechar_documento(&mut self, cx: &mut Cx) {
        self.confirmar_edicao(cx);
        self.confirm_event(cx);
        match self.host.front() {
            Some(i) if self.host.active_file().is_some() => self.close_form_tab(cx, i),
            _ => self.status = Some("nothing to close — no form open".into()),
        }
    }

    /// Closes the form tab at `i`, unless that would throw work away.
    pub(super) fn close_form_tab(&mut self, cx: &mut Cx, i: usize) {
        self.confirmar_edicao(cx);
        self.confirm_event(cx);
        if self.host.is_form_dirty(i) {
            self.status = Some(Self::TRABALHO_NAO_SALVO.into());
            self.sincronizar(cx);
            return;
        }
        if self.host.close_form(i) {
            self.front_form_changed(cx);
            self.status = Some("form closed".into());
        }
    }

    /// Another form came to the front, or none is left: the canvas, the
    /// Inspector and the Explorer follow it.
    pub(super) fn front_form_changed(&mut self, cx: &mut Cx) {
        self.design_language = None;
        self.design_locale = None;
        self.reabrir_no_canvas(cx);
        let form = self.host.doc().is_some();
        match self.abas.front_after_form(form) {
            true => self.show_center(cx, Center::Code),
            false if form => self.show_center(cx, Center::Design),
            false => self.show_welcome(cx),
        }
        self.sincronizar(cx);
        self.redraw_panel_list(cx, Panel::Explorer, id!(explorer_body.explorer_list));
    }

    #[note("ide-app-build-ideapp-save-before-build")]
    pub(super) fn save_before_build(&mut self, cx: &mut Cx) -> bool {
        // With the option on, EVERY open file goes, not only the one in view.
        let all = crawrad_project::workspace::read_preferences().save_before_build;
        if (all && !self.save_all(cx)) || (self.save_editor_file(cx) && self.editor_sujo()) {
            return false;
        }
        // The form reaches the disk with its code, or a crash loses the design.
        if let (Some(d), Some(p)) = (self.host.doc(), self.host.active_file())
            && crawrad_project::form_file::is_form(p)
            && (d.revision() != self.host.saved_revision() || !p.exists())
            && let Some(Err(e)) = self.save_form_file()
        {
            self.status = Some(format!("save failed: {e}"));
            return false;
        }
        true
    }

    #[note("ide-app-build-ideapp-prepare-build")]
    pub(super) fn prepare_build(&mut self, cx: &mut Cx) -> bool {
        if self.host.doc().is_none() {
            let game = self
                .active_member_folder()
                .and_then(|m| generator::generate_game(&m));
            if let Some(Err(why)) = game {
                self.status = Some(generator::refusal(why));
                return false;
            }
            return self.save_before_build(cx);
        }
        self.gerar_projeto(cx, generator::EmptyHandlers::Remove);
        let status = self.status.as_deref();
        !status.is_some_and(generator::refused)
    }

    #[note("ide-app-build-ideapp-gerar-projeto")]
    pub(super) fn gerar_projeto(&mut self, cx: &mut Cx, empty: generator::EmptyHandlers) {
        // Generating rewrites the user's files. With a diff review pending it
        // threw the review's own rendering away — the proposed line vanished
        // from the editor while the bar at the top went on offering to accept
        // it — and accepting afterwards would have written a stale original
        // over the freshly generated code. Saving already refuses here; so
        // does generating.
        if self.has_any_pending_diff_review() {
            // Through `refusal`, so `generator::refused` recognises it: otherwise
            // `run.start` over MCP would sail past a generation that never ran.
            self.status = Some(generator::refusal(format!(
                "cannot generate: {}",
                super::diff_review::REVIEW_PENDING
            )));
            return;
        }
        if !self.save_before_build(cx) {
            return;
        }
        let Some(destino) = self.membro() else {
            self.status = Some(generator::refusal(generator::NO_MEMBER));
            return;
        };
        // The package name comes out BEFORE the document: it requires all of `&self`.
        let pacote = generator::package_name_in(&destino);
        let plano = match self.host.doc() {
            Some(d) => generator::prepare(&destino, &mut (), &d.own_ir(), &pacote, empty),
            None => {
                self.status = Some(generator::with_no_form(&destino));
                return;
            }
        };
        let plano = match plano {
            Ok(p) => p,
            Err(e) => {
                self.status = Some(e);
                return;
            }
        };
        if let Some(tx) = plano.unlink()
            && let Some(d) = self.host.doc_mut()
            && let Err(e) = d.apply(tx)
        {
            self.status = Some(format!("doc: {e}"));
        }
        let had_target = generator::has_a_target(&destino);
        self.status = Some(generator::write(&destino, plano, &mut ()));
        // rust-analyzer checks again: what it said was of the code before this.
        self.lsp_notificar_salvamento(&destino.join("src/main.rs"));
        if let Some(aviso) = self
            .host
            .doc()
            .and_then(|d| crawrad_project::creation::third_party_dependencies(d.ir(), &destino))
        {
            self.status = Some(match self.status.take() {
                Some(s) => format!("{s} — {aviso}"),
                None => aviso,
            });
            self.lsp_reload_workspace();
        }
        if !had_target && generator::has_a_target(&destino) {
            self.lsp_reload_workspace();
        }
        self.redraw_panel_list(cx, Panel::Explorer, id!(explorer_body.explorer_list));
        if self.host.center().is_text() {
            let texto = self.texto_do_centro();
            makepad_code_editor::code_view::follow_text(&self.code_view(), cx, &texto);
            // The unit exists on disk now, so it becomes editable.
            self.editavel = self.editable_file();
            self.aplicar_somente_leitura(cx);
            self.base_na_vista = texto.clone();
            self.texto_na_vista = texto;
            self.refresh_change_bars(cx);
        }
    }

    #[note("ide-app-build-ideapp-rodar-projeto")]
    pub(super) fn rodar_projeto(&mut self, cx: &mut Cx) {
        if self.build_tasks.is_running("build") {
            self.status = Some(self.build.refuse_busy());
            return;
        }
        if let Some(pid) = self.app_run.running().or_else(|| {
            self.mcp_server
                .as_mut()
                .and_then(|s| s.running_process.running())
        }) {
            self.status = Some(crawrad_project::app_run::already_running_message(pid));
            return;
        }
        // Run on chose Android (#157): the APK, not the desktop build.
        let member = self.active_member_folder();
        if member
            .as_deref()
            .is_some_and(crawrad_project::android_run::runs_on_android)
        {
            let Some((raiz, pacote)) = self.alvo_do_cargo().filter(|_| self.prepare_build(cx))
            else {
                return;
            };
            let started = self.android_run.run_chosen(&raiz, &pacote);
            if started.is_ok() {
                self.show_panel(cx, Panel::DeviceLog);
            }
            self.status = Some(started.unwrap_or_else(|why| why));
            return;
        }
        self.build.mode = BuildMode::Run;
        if !self.prepare_build(cx) {
            return;
        }
        let Some((raiz, pacote)) = self.alvo_do_cargo() else {
            self.status = Some("no Cargo project open — nothing to build".into());
            return;
        };
        let call = crawrad_os::process::CargoCall::build(&pacote, &raiz);
        let cmd_line = format!("cargo build -p {pacote}");
        self.build.start_run(
            BuildMode::Run,
            build_progress::BuildProgress::new("Running", &pacote, &cmd_line),
        );
        let now = std::time::Instant::now();
        let id = self.build_tasks.spawn("build", move |reporter| {
            crawrad_project::build_run::into_card(call, reporter, Default::default());
        });
        self.build.running = Some((BuildMode::Run, id, now));
        self.build_clock = cx.start_timeout(0.1);
        self.status = Some("building… (first time takes a minute)".into());
        self.draw_build(cx);
        self.draw_build_run(cx);
    }

    fn finish_build_mode(&mut self, cx: &mut Cx, mode: crate::ide_app::dialogos::build::BuildMode) {
        if self.build.after_finish(mode, std::time::Instant::now()) {
            self.open_build(cx);
        }
        if self.build.needs_tick() {
            self.build_clock = cx.start_timeout(0.1);
        }
    }

    #[note("ide-app-build-ideapp-bombear-build")]
    pub(super) fn bombear_build(&mut self, cx: &mut Cx) {
        // A browser Run writes its own card, and the window adopts it (#159).
        // A browser or Android Run writes its own card (#159, #157).
        for card in self.background_cards() {
            self.build.adopt(BuildMode::Run, card);
            self.draw_build(cx);
            self.draw_build_run(cx);
        }
        let web = self.web_run.pump().map(|(status, url)| {
            url.map(|u| crawrad_runtime::shell::open_url(&u));
            status
        });
        let status = web.or_else(|| self.android_run.pump());
        if let Some(status) = status.or_else(|| self.publishing.pump()) {
            self.status = Some(status);
            self.refresh(cx);
        }
        if self.android_run.log_version() != self.android_log_version {
            self.write_device_log(cx);
            self.sincronizar(cx);
        }
        for end in self.app_run.pump() {
            self.report_panics(cx, end);
        }
        self.pump_tests(cx);
        let events = self.build_tasks.drain();
        for (_, event) in events {
            match event {
                TaskEvent::Progress(text) => {
                    if let Some((pipe, line)) = build_progress::decode_line(&text)
                        && let Some((mode, _, _)) = self.build.running
                    {
                        if let Some(run) = self.build.run_mut(mode) {
                            run.feed(pipe, line);
                        }
                        self.draw_build(cx);
                        self.draw_build_run(cx);
                    }
                }
                TaskEvent::Done(outcome) => {
                    let (mode, elapsed) = self.build.take_running();
                    let mut diags = diagnostics_model::parse_diagnostics(&outcome.stdout);
                    diagnostics_model::append_diagnostics(&mut diags, &outcome.stderr);
                    self.build.update_diagnostics(&diags);
                    self.diagnosticos = Some(diags.clone());
                    self.host.start_team_lints(self.membro().as_deref(), &diags);

                    let is_success = outcome.success && self.build.errors_count == 0;
                    let (errors, warnings) = (self.build.errors_count, self.build.warnings_count);
                    if let Some(run) = self.build.run_mut(mode) {
                        run.finish(build_progress::Finish {
                            success: is_success,
                            cancelled: outcome.cancelled,
                            errors,
                            warnings,
                            elapsed,
                        });
                    }
                    self.finish_build_mode(cx, mode);

                    let (raiz_opt, pacote) = self
                        .alvo_do_cargo()
                        .map(|(r, p)| (Some(r), p))
                        .unwrap_or_else(|| (self.raiz(), "project".into()));
                    let artefatos = diagnostics_model::extract_artifacts(&outcome.stdout);
                    let report = crawrad_project::build_report::from_outcome(
                        raiz_opt.as_deref(),
                        pacote,
                        mode,
                        self.build.profile,
                        &self.build.selected_targets,
                        &artefatos,
                        &diags,
                        is_success,
                        self.build.errors_count,
                        self.build.warnings_count,
                    );
                    let summary_lines =
                        self.build
                            .closing_summary(&report, outcome.cancelled, raiz_opt.as_deref());
                    if let Some(run) = self.build.run_mut(mode) {
                        run.append_log_line("");
                        run.append_log_lines(summary_lines);
                    }

                    // The Problems panel: the full log, why it stopped, the list.
                    let log = self.build.run(mode).map(|r| r.log().to_vec());
                    self.problems.log = log.unwrap_or_default();
                    self.write_output(cx);
                    let failed = (!is_success).then_some((mode == BuildMode::Run, elapsed));
                    self.refresh_problems(cx, failed);
                    if !outcome.cancelled {
                        match crawrad_os::process::after_build(Ok(outcome.clone())) {
                            crawrad_os::process::AfterBuild::Launch => {
                                if mode == BuildMode::Run {
                                    self.esconder_painel(cx, Panel::Problems);
                                }
                                self.lancar_projeto(cx, &artefatos)
                            }
                            crawrad_os::process::AfterBuild::Report(frase) => {
                                // Build or Run: the error opens Problems (owner, 11/12).
                                self.status = Some(frase);
                                self.show_panel(cx, Panel::Problems);
                                self.write_problems(cx);
                            }
                        }
                    } else {
                        self.status = Some("build cancelled".into());
                    }

                    self.draw_build(cx);
                    self.draw_build_run(cx);
                    self.apply_diagnostics_decorations(cx);
                    self.sincronizar(cx);
                }
                TaskEvent::Failed(err) => {
                    let (mode, elapsed) = self.build.take_running();
                    self.build.finish_failed_run(mode, elapsed, &err);
                    self.finish_build_mode(cx, mode);
                    self.status = Some(if err == crawrad_os::tasks::NO_ANSWER {
                        "the build thread ended without answering".into()
                    } else {
                        err
                    });
                    self.show_panel(cx, Panel::Problems);
                    self.draw_build(cx);
                    self.draw_build_run(cx);
                    self.sincronizar(cx);
                }
            }
        }
    }

    #[note("ide-app-build-ideapp-lancar-projeto")]
    pub(super) fn lancar_projeto(
        &mut self,
        cx: &mut Cx,
        artefatos: &[crate::view_models::diagnostics_model::CompiledArtifact],
    ) {
        let Some((raiz, pacote)) = self.alvo_do_cargo() else {
            self.status = Some("built — but the project folder is no longer there".into());
            return;
        };
        if self.build.mode != crate::ide_app::dialogos::build::BuildMode::Run {
            self.status = Some(crawrad_project::build_report::non_run_status(
                self.build.mode,
                &pacote,
            ));
            return;
        }
        // The browser or a window: the project's remembered answer (#182).
        // For a project of one platform that is simply what it is.
        if self
            .active_member_folder()
            .is_some_and(|m| crawrad_project::web_run::is_web_member(&m))
        {
            self.status = Some(self.web_run.start(&raiz, &pacote));
            return;
        }
        if !crawrad_project::workspace::has_binary(&raiz, &pacote) {
            self.status = Some(format!(
                "built — {pacote} is a library, so there is nothing to run"
            ));
            return;
        }
        let mut sem_depurador = String::new();
        if !self.host.debug_mut().take_run_without_debugger() {
            let exe = artefatos
                .iter()
                .find(|a| a.package_name == pacote && a.executable.is_some())
                .and_then(|a| a.executable.clone());
            match exe.map(|exe| self.start_debugging(cx, exe, &raiz)) {
                Some(Ok(())) => {
                    self.status = Some(format!("built — {pacote} running under the debugger"));
                    return;
                }
                Some(Err(why)) => sem_depurador = format!(" without the debugger ({why})"),
                None => {
                    sem_depurador =
                        " without the debugger (no executable in the build output)".into()
                }
            }
        }
        let mut cmd = crawrad_os::process::CargoCall::run(&pacote, &raiz).command();
        if let Some(ref lang) = self.run_language
            && !lang.is_empty()
            && lang != "system"
        {
            cmd.env(crawrad_codegen::locales::LANG_ENV, lang);
        }
        match self.app_run.start(cmd, &pacote, &raiz) {
            Ok(()) => self.status = Some(format!("built — {pacote} running{sem_depurador}")),
            Err(e) => self.status = Some(format!("built, but could not launch: {e}")),
        }
    }
}

impl IdeApp {
    /// The cards that are written in the background, each by its own work.
    fn background_cards(&mut self) -> impl Iterator<Item = build_progress::BuildProgress> + use<> {
        let cards = [
            self.web_run.card(),
            self.android_run.card(),
            self.publishing.card(),
        ];
        cards.into_iter().flatten()
    }

    /// Publishes the active project for other computers, with what is on the screen saved.
    pub(super) fn publish_desktop(&mut self, cx: &mut Cx) {
        if !self.prepare_build(cx) {
            return;
        }
        let (root, member) = (self.raiz(), self.active_member_folder());
        self.status = Some(
            self.publishing
                .start_program(root.as_deref(), member.as_deref()),
        );
        self.sincronizar(cx);
    }

    /// **Publishes the active web project as a plain folder** (#156).
    ///
    /// Into `<project>/publish`, which is a place the person keeps, and not
    /// `target/`, which `cargo clean` empties. The page itself is the one
    /// the dev server already serves -- `crawrad_project::web_run` builds
    /// it, and this only says where it went.
    #[note("ide-app-build-ideapp-publish-web")]
    pub(super) fn publish_web(&mut self, cx: &mut Cx) {
        let (root, member) = (self.raiz(), self.active_member_folder());
        self.status = Some(
            self.publishing
                .start_page(root.as_deref(), member.as_deref()),
        );
        self.sincronizar(cx);
    }
}
