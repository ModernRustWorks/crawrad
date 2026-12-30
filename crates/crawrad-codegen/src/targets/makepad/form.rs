//! Makepad native `<form>.designer.rs` code generation.

use super::actions::gerar_despacho_acoes;
use super::caption_bar;
use super::components;
use super::drawing;
use super::layout::{has_widget, is_inside_container, text, visibility_expression};
use crate::{Erro, identificador};
use crawrad_ir::{Document, Node};
use crawrad_note::note;

pub fn form_designer_rs(
    doc: &Document,
    reg: &crawrad_registry::Registry,
    root: &Node,
    form_type: &str,
    emitted: &[&Node],
) -> Result<String, Erro> {
    form_designer_rs_with_base(doc, reg, root, form_type, emitted, &[], false)
}

#[note("targets-makepad-form-reported-events")]
pub(crate) fn reported_events(
    reg: &crawrad_registry::Registry,
    base: &Document,
    above: &[Document],
) -> Result<Vec<crate::events::WiredEvent>, Erro> {
    let root = base.node(&base.root).ok_or(Erro::SemRaiz)?;
    let form_name = identificador(root.name())?;
    let type_name = crate::tipo_do_form(&form_name);
    let emitted: Vec<&Node> = base
        .in_paint_order()
        .iter()
        .filter_map(|id| base.node(id))
        .filter(|n| {
            let effective = reg.effective_class(&n.class);
            super::CLASSES.contains(&effective) || components::terceiro(reg, &n.class).is_some()
        })
        .collect();
    let emitted: Vec<&Node> = match crate::resolve_bases(above) {
        Some(top) => emitted
            .into_iter()
            .filter(|n| !base.is_inherited(&n.id, &top))
            .collect(),
        None => emitted,
    };
    let (_, reported) = form_designer_rs_inner(FormDesignerInput {
        doc: base,
        reg,
        root,
        form_type: &type_name,
        emitted: &emitted,
        bases: above,
        is_base: true,
        is_main: false,
        secondary_forms: &[],
    })?;
    Ok(reported)
}

/// Inputs for emitting a Makepad `<form>.designer.rs` file.
pub(crate) struct FormDesignerInput<'a> {
    pub doc: &'a Document,
    pub reg: &'a crawrad_registry::Registry,
    pub root: &'a Node,
    pub form_type: &'a str,
    pub emitted: &'a [&'a Node],
    pub bases: &'a [Document],
    pub is_base: bool,
    pub is_main: bool,
    pub secondary_forms: &'a [String],
}

#[note("targets-makepad-form-form-designer-rs-with-base")]
pub(crate) fn form_designer_rs_with_base(
    doc: &Document,
    reg: &crawrad_registry::Registry,
    root: &Node,
    form_type: &str,
    emitted: &[&Node],
    bases: &[Document],
    is_base: bool,
) -> Result<String, Erro> {
    form_designer_rs_for_project(FormDesignerInput {
        doc,
        reg,
        root,
        form_type,
        emitted,
        bases,
        is_base,
        is_main: true,
        secondary_forms: &[],
    })
}

/// Generates `<form>.designer.rs` for a Makepad form inside a single- or multi-form project.
pub(crate) fn form_designer_rs_for_project(input: FormDesignerInput<'_>) -> Result<String, Erro> {
    Ok(form_designer_rs_inner(input)?.0)
}

fn form_designer_rs_inner(
    input: FormDesignerInput<'_>,
) -> Result<(String, Vec<crate::events::WiredEvent>), Erro> {
    let FormDesignerInput {
        doc,
        reg,
        root,
        form_type,
        emitted,
        bases,
        is_base,
        is_main,
        secondary_forms,
    } = input;
    let has_screen_host = is_main && !secondary_forms.is_empty();
    let has_toast = emitted.iter().any(|n| n.class == "Toast") || has_screen_host;
    let has_appbar = emitted
        .iter()
        .any(|n| n.class == "ToolBar" && super::components::tool_bar::is_app_bar(n));
    let tab_bar_fields: Vec<String> = emitted
        .iter()
        .filter(|n| n.class == "TabBar")
        .map(|n| identificador(n.name()))
        .collect::<Result<_, _>>()?;
    // the whole chain above, folded: what this form inherits
    let base = crate::resolve_bases(bases);
    let base = base.as_ref();
    // THE WINDOW TITLE is the form's `Text`, as in the egui target
    // (`targets/egui/main_app.rs`, `.with_title(…)`), and as in a classic RAD IDE, where
    // `Form1.Caption` IS the title bar.
    //
    // It was left out until 2026-09-17, and the generated application opened saying
    // **"Makepad"** — the framework name, which is the default in
    // `makepad-platform-1.0.0/src/window.rs:110`. Both targets showed the
    // same form with two different titles, and the Makepad one belonged neither to the
    // user nor to the product.
    let titulo = crate::literal(&text(root));

    let rect_form = root
        .rect()
        .unwrap_or(crawrad_ir::Rect::new(0.0, 0.0, 800.0, 600.0));

    // The window IS the form. It does not grow to swallow a component left
    // outside the form's own rect: that silently broke what the Designer
    // promises — the owner saw it as a window that got bigger at run time,
    // with a margin on the right that was not in the design (the old code
    // added `+30` horizontally and `+40` vertically per stray component).
    // A component outside the form is simply not seen when the app runs,
    // exactly as in the Designer, and the canvas already marks it with a
    // numbered badge on the edge.
    // Only its own smallest size may open it larger.
    let smallest = crate::targets::shared::smallest_window(root);
    let max_w = rect_form.w.max(smallest.0);
    let max_h = rect_form.h.max(smallest.1);

    let mut dsl_emitted = emitted.to_vec();
    dsl_emitted.sort_by_key(|n| {
        n.class == "Badge"
            && n.props.get("associate").is_some_and(|v| match v {
                crawrad_ir::Value::Ref(s) | crawrad_ir::Value::Str(s) => !s.is_empty(),
                _ => false,
            })
    });

    // Makepad has one widget tree, so the derived form draws the base's
    // components itself, from the resolved form (the base under the derived
    // overrides). Their state is reached through `Deref`, their clicks through
    // the base's own dispatch.
    let resolved = base
        .filter(|_| !is_base)
        .and_then(|b| doc.resolve_inheritance(b).ok());
    let inherited: Vec<&Node> = match (&resolved, base) {
        (Some(full), Some(b)) => full
            .in_paint_order()
            .iter()
            .filter_map(|id| full.node(id))
            .filter(|n| full.is_inherited(&n.id, b))
            .filter(|n| {
                super::CLASSES.contains(&n.class.as_str())
                    || components::terceiro(reg, &n.class).is_some()
            })
            .collect(),
        _ => Vec::new(),
    };
    let drawn = inherited
        .iter()
        .map(|n| (resolved.as_ref().unwrap_or(doc), *n));
    let drawn: Vec<(&Document, &Node)> = drawn
        .chain(dsl_emitted.into_iter().map(|n| (doc, n)))
        .collect();

    let mut components_dsl = String::new();
    for &(d, n) in &drawn {
        if is_inside_container(d, reg, &n.id) {
            continue;
        }
        let rect = d
            .rect_in_form(&n.id)
            .unwrap_or(crawrad_ir::Rect::new(0.0, 0.0, 80.0, 24.0));

        let comp_dsl = components::emit_dsl(d, reg, n, rect.x, rect.y, rect.w, rect.h)?;
        components_dsl.push_str(&comp_dsl);
    }

    // **THE GREY-OUT LAYER, AFTER EVERY CONTROL SO IT DRAWS ON TOP.**
    //
    // The grey-out layers, over every control; those of a container's children go
    // in it, with them
    for &(d, n) in &drawn {
        if !is_inside_container(d, reg, &n.id) {
            let rect = d
                .rect_in_form(&n.id)
                .unwrap_or(crawrad_ir::Rect::new(0.0, 0.0, 80.0, 24.0));
            components_dsl.push_str(&components::dim_layer(d, reg, n, rect)?);
        }
    }

    let mut fields = String::new();
    let mut default_fields = String::new();
    // A dataset with persistent fields gets a type of its own (#126).
    let mut dataset_types = String::new();
    for n in emitted {
        let field = identificador(n.name())?;
        // **A THIRD-PARTY TYPE COMES WRITTEN IN FULL**, with its crate
        // module: `gauge_crawrad::Gauge`. A native one remains the bare name,
        // because its type is EMITTED inside the user's project and not
        // imported from any crate — proving this is generation, not
        // disguised interpretation.
        let is_inheriting = crate::heirs::own_desc(reg, n).is_some();
        let class_name = if is_inheriting {
            reg.effective_class(&n.class).to_string()
        } else {
            match components::terceiro(reg, &n.class) {
                Some(d) => format!("{}::{}", d.crate_module, d.class),
                None => n.class.clone(),
            }
        };
        let init = components::emit_default_com(reg, doc, n);
        let typed = super::dataset_fields::fields_of(doc, n)?;
        let (class_name, init) = match typed.is_empty() {
            true => (class_name, init),
            false => {
                let name = super::dataset_fields::type_name(&field);
                let shown = super::dataset_fields::displays_of(doc, n, &typed);
                dataset_types.push_str(&super::dataset_fields::type_code(
                    &field,
                    &class_name,
                    &typed,
                    &shown,
                ));
                (name.clone(), format!("{name}::new({init})"))
            }
        };
        fields.push_str(&format!("    pub {field}: {class_name},\n"));
        default_fields.push_str(&format!("            {field}: {init},\n"));

        if let Some(desc) = crate::heirs::own_desc(reg, n)
            && !desc.crate_module.is_empty()
        {
            let ext_type = format!("{}::{}", desc.crate_module, desc.class);
            let ext_init =
                crate::targets::makepad::components::third_party_literal(reg, doc, n, desc);
            fields.push_str(&format!("    pub {field}_ext: {ext_type},\n"));
            default_fields.push_str(&format!("            {field}_ext: {ext_init},\n"));
        }
    }

    // A control linked to an Action runs it and takes its state
    let links = super::action_link::action_links(doc, emitted)?;
    let actions = gerar_despacho_acoes(reg, doc, emitted)? + &links.dispatch;

    // THE FORM'S OWN EVENTS — 21 of the 22 the `Form` class offers, including
    // all eight that carry a parameter. The why, and the one that stays out,
    // are written at length in `form_events`.
    let control_fields: Vec<String> = emitted
        .iter()
        .filter(|n| has_widget(reg, &n.class))
        .map(|n| identificador(n.name()))
        .collect::<Result<_, _>>()?;
    let eventos = super::form_events::form_events_for_screen(root, &control_fields, is_main)?;
    // Tab first, so the text box rule never sees a Tab it moved
    let text_box_enter = super::tab_order::tab_key_call(reg, doc, emitted, has_screen_host)?
        + &text_box_enter_call(emitted)?;
    let on_create_call = format!("{}{}", super::language::start_line(), eventos.on_create);

    // The form's own Color, unless it is transparent (= the theme's)
    let form_color = match root.props.get("color") {
        Some(crawrad_ir::Value::Color(c)) if c.a > 0 => {
            Some(crate::targets::shared::dsl_colour(&c.to_hex()))
        }
        _ => None,
    };
    // A light form is a white page, and `thSystem` is one in the browser
    let light_page = page_light(root);
    // The same answer `form_background` gives, and it gives it to the floating
    // label of #33 as well: one place says what the form paints.
    let bg_color = form_background(root);
    let bg_color = bg_color.as_str();
    let show_bg = paints_background(root);
    let light_page_call = if form_color.is_none() && light_page == PageLight::InBrowser {
        "            #[cfg(target_arch = \"wasm32\")]\n\
         \x20           crawrad_runtime_makepad::look::light_page(cx, &self.ui);\n"
    } else {
        ""
    };

    let bound_controls = crate::targets::data_binding::collect_bound_controls(doc, emitted)?;
    let dataset_actions = crate::targets::data_binding::collect_dataset_actions(doc, emitted)?;

    let mut sync_lines = String::new();
    let typed_datasets = crate::targets::data_binding::typed_datasets(doc, emitted)?;
    let datasets = crate::targets::data_binding::with_typed(
        crate::targets::data_binding::active_datasets(&bound_controls, &dataset_actions),
        &typed_datasets,
    );
    let datasets = crate::targets::data_binding::with_charts(doc, emitted, datasets)?;
    let followed = crate::targets::data_binding::followed_datasets(
        doc,
        emitted,
        &datasets,
        &typed_datasets,
        &bound_controls,
    )?;
    sync_lines.push_str(&crate::targets::data_binding::follow_datasets(&followed));
    for a in &dataset_actions {
        if !a.has_on_update {
            let expr =
                crate::targets::data_binding::dataset_action_enabled_expr(&a.operation, "adapter");
            let grids = crate::targets::data_binding::grids_of(doc, emitted, &a.dataset_name)?;
            let changing = if matches!(a.operation.as_str(), "Post" | "Cancel") && !grids.is_empty()
            {
                let asked = crate::targets::data_binding::asked_of_grids(&grids, "is_changing()");
                format!(" || {asked}")
            } else {
                String::new()
            };
            sync_lines.push_str(&format!(
                "        self.form.{}.enabled = self.{}_adapter.as_ref().is_some_and(|adapter| {expr}){changing};\n",
                a.action_name, a.dataset_name
            ));
        }
    }
    sync_lines.push_str(&links.pre_sync);
    sync_lines.push_str(&crate::targets::data_binding::bound_controls_readonly_sync(
        &bound_controls,
        "self.form.",
    ));
    sync_lines.push_str(&crate::targets::data_binding::makepad_dates_to_model(
        &bound_controls,
    ));
    sync_lines.push_str(&crate::targets::data_binding::makepad_model_to_widget(
        &bound_controls,
    ));
    let dataset_grids = crate::targets::data_binding::dataset_grids(doc, emitted, &datasets, true)?;
    sync_lines.push_str(&crate::targets::data_binding::grids_follow_datasets(
        doc, emitted,
    )?);
    sync_lines.push_str(&crate::targets::data_binding::makepad_dataset_grid_follow(
        doc,
        emitted,
        &dataset_grids,
    )?);

    let mut usa_fracao = false;
    let mut usa_shader = false;
    // what components keep in the `App` itself (a Timer's interval)
    let mut app = super::components::codegen::AppState::default();
    if has_screen_host {
        app.uses
            .push_str("use crawrad_runtime_makepad::screens::CrawradScreenHostWidgetRefExt;\n");
    }
    if is_main && has_toast {
        app.uses
            .push_str("use crawrad_runtime_makepad::toast::CrawradToastOverlayWidgetRefExt;\n");
    }
    if let Some(db_app) =
        crate::targets::data_binding::makepad_app_state_with(&bound_controls, &followed)
    {
        app.uses.push_str(&db_app.uses);
        app.field.push_str(&db_app.field);
    }
    let (active_control, active_field) = super::tab_order::active_control_call(reg, doc, emitted)?;
    app.field.push_str(active_field);
    if !dataset_grids.is_empty() {
        app.uses.push_str("use crawrad_binding::GridFollow;\n");
    }
    let charts = crate::targets::data_binding::makepad_chart_fields(doc, emitted)?;
    if !charts.is_empty() {
        app.uses.push_str("use crawrad_binding::ChartFollow;\n");
        app.field.push_str(&charts);
    }
    app.field
        .push_str(&crate::targets::data_binding::makepad_dataset_grid_fields(
            &dataset_grids,
        ));
    // WindowState — the window id comes with the first geometry event,
    // and the platform op maximizes or minimizes it once
    let window_op = match root.props.get("window_state") {
        Some(crawrad_ir::Value::Enum(s)) if s == "wsMaximized" => Some("MaximizeWindow"),
        Some(crawrad_ir::Value::Enum(s)) if s == "wsMinimized" => Some("MinimizeWindow"),
        _ => None,
    };
    // The title bar is drawn inside the window: the form keeps its height (#420).
    if is_main {
        let caption = if frameless(root) { "hide" } else { "make_room" };
        app.handle
            .push_str(&caption_bar::opening_rs(caption, max_w, max_h));
    }
    // Maximized within the work area (#405): tried on every event until the
    // window is there to take it -- the first geometry event comes before
    // the window is visible, and the next may already be a maximize. The
    // maximize button shows the restore glyph while maximized (#404).
    app.handle.push_str(caption_bar::FOLLOW_WINDOW_RS);
    // The form's controls follow the window by their Anchors
    let splits = !crate::targets::splitters::splits(doc).is_empty();
    let shown = resolved.as_ref().unwrap_or(doc);
    let followers: Vec<&Node> = inherited.iter().chain(emitted).copied().collect();
    let placing = super::anchors::anchors_call(reg, shown, &followers, splits)?;
    app.handle.push_str(&placing.handle);
    app.field.push_str(&placing.field);
    let (place_table, place_method, place_sync) = (&placing.table, &placing.method, &placing.sync);
    if !placing.table.is_empty() {
        app.uses
            .push_str("use crawrad_runtime_makepad::bounds::{Anchors, Bounds, Designed, place};\n");
    }
    // RememberWindow — asked before the two below, which it answers for
    let remembers = is_main
        && matches!(
            root.props.get("makepad.remember_window"),
            Some(crawrad_ir::Value::Bool(true))
        );
    let as_designed = |line: String| {
        if remembers {
            format!("if !remembered {{ {line} }}")
        } else {
            line
        }
    };
    // Only the form that owns the window places it: one shown over it gets the
    // same first geometry event, and would take the window from where it is.
    let window_op = window_op.filter(|_| is_main);
    let centred = is_main
        && matches!(root.props.get("position"), Some(crawrad_ir::Value::Enum(s)) if s == "poScreenCenter");
    if remembers {
        // By its name alone: Makepad's `Live` refuses a path as the type of a field
        app.uses
            .push_str("use crawrad_runtime_makepad::remember::WindowMemory;\n");
        app.field
            .push_str("    #[rust]\n    pub crawrad_window_memory: WindowMemory,\n");
        let answer = if window_op.is_some() || centred {
            "let remembered = "
        } else {
            ""
        };
        app.handle.push_str(&format!(
            "        {answer}self.crawrad_window_memory.follow(cx, event, env!(\"CARGO_PKG_NAME\"));\n",
        ));
    }
    if let Some(op) = window_op {
        let place = format!("cx.push_unique_platform_op(CxOsOp::{op}(e.window_id));");
        once_with_its_size(&mut app, "crawrad_window_placed", &as_designed(place));
    }
    if is_main && smallest != (0.0, 0.0) {
        let (wide, high) = smallest;
        let limit = format!(
            "crawrad_runtime_makepad::caption::limit(cx, &self.ui, e.window_id, dvec2({wide:.1}, {high:.1}));"
        );
        once_with_its_size(&mut app, "crawrad_window_limited", &limit);
    }
    // Position poScreenCenter — the window is centred on its monitor
    // once, when the first geometry event brings its id and its size
    if centred {
        let centre = as_designed("crawrad_runtime_makepad::window::centre(cx, e);".into());
        once_with_its_size(&mut app, "crawrad_window_centred", &centre);
    }
    let synced = inherited
        .iter()
        .map(|n| (resolved.as_ref().unwrap_or(doc), *n, true));
    let synced: Vec<(&Document, &Node, bool)> = synced
        .chain(emitted.iter().map(|n| (doc, *n, false)))
        .collect();
    let none_open = super::menus::none_open(doc, emitted)?;
    let mut before_widgets = String::new();
    for (doc, n, is_inherited) in synced {
        let field = identificador(n.name())?;
        if crate::heirs::own_desc(reg, n).and_then(|d| d.inherits) == Some("SpinEdit") {
            let hooks_use = "use crawrad_runtime::SpinEditHooks;\n";
            if !app.uses.contains(hooks_use) {
                app.uses.push_str(hooks_use);
            }
        }
        // the base's runtime state (a Timer's tick) stays the base's
        if !is_inherited && let Some(part) = components::app_state(doc, n, &field)? {
            if !app.uses.contains(&part.uses) {
                app.uses.push_str(&part.uses);
            }
            app.field.push_str(&part.field);
            app.handle.push_str(&part.handle);
        }
        let component = components::for_class(reg.effective_class(&n.class));
        if let Some(line) = component.and_then(|c| c.before_widgets(n, &field)) {
            // with a menu open, what is pressed is the menu, not what is under it; it is
            // asked before the press closes the menu
            if let Some(none_open) = &none_open {
                if before_widgets.is_empty() {
                    (app.handle).push_str(&format!("        let no_menu_open = {none_open};\n"));
                }
                before_widgets.push_str("        if no_menu_open {\n    ");
                before_widgets.push_str(&format!("{line}        }}\n"));
            } else {
                before_widgets.push_str(&line);
            }
        }
        if has_widget(reg, &n.class) {
            let vis_expr = visibility_expression(doc, reg, n)?;
            // A class that adopts a makepad leaf widget drives visibility on
            // the `<View>` wrapper its emitter writes, never on the leaf: the
            // leaf's own `set_visible` is makepad's empty default and does
            // nothing at all. See the note on `needs_visibility_wrapper`.
            let vis_id = if components::needs_visibility_wrapper(reg.effective_class(&n.class)) {
                format!("{field}_vis")
            } else {
                field.clone()
            };
            sync_lines.push_str(&format!(
                "        self.ui.widget(id!({vis_id})).set_visible(cx, {vis_expr});\n"
            ));
            // Dimmed and, for a Button, no clicks (the runtime knows which
            // call each widget needs)
            let effective = reg.effective_class(&n.class);
            if components::has_enabled_field(effective) {
                sync_lines.push_str(&format!(
                    "        crawrad_runtime_makepad::enabled::apply(cx, &self.ui, id!({field}), self.form.{field}.enabled);\n"
                ));
            }
            // The layer shows only where the control is BOTH drawn and
            // disabled: a hidden control must not leave a grey patch behind.
            if components::needs_dim_overlay(effective) {
                sync_lines.push_str(&format!(
                    "        self.ui.widget(id!({field}_dim)).set_visible(cx, {vis_expr} && !self.form.{field}.enabled);\n"
                ));
            }
            // A control a Splitter moves takes its new box each sync
            let t = crate::targets::splitters::terms(doc, n, "self.form.");
            if t.iter().any(|s| !s.is_empty()) {
                let at = format!("self.form.{field}");
                sync_lines.push_str(&format!(
                    "        crawrad_runtime_makepad::split::place(cx, &self.ui.widget(id!({field})), {at}.left{}, {at}.top{}, {at}.width{}, {at}.height{});\n",
                    t[0], t[1], t[2], t[3]
                ));
            }
            // The font and the background, where the class has them
            sync_lines.push_str(&super::look::sync_com(doc, reg, n, &field));
            // **DECLARED DRAWING HAS A PART THAT ONLY EXISTS AT RUNTIME.**
            //
            // `live_design!` is text compiled once; a gauge bar
            // changes while the application runs. What the manifest declares became
            // a widget tree in `emit_dsl`; what depends on dynamic values becomes these
            // lines.
            let r = doc
                .rect_in_form(&n.id)
                .unwrap_or(crawrad_ir::Rect::new(0.0, 0.0, 80.0, 24.0));
            // The Shape is one Sdf2d shader in its draw_bg
            usa_shader |= n.class == "Shape";
            let has_inherits = crate::heirs::own_desc(reg, n).is_some();
            if !has_inherits
                && let Some(desc) = components::terceiro(reg, &n.class)
                && let Some(d) = super::declarado::desenho(&field, desc, r.w, r.h)
            {
                usa_fracao |= d.usa_fracao;
                usa_shader |= d.usa_shader;
                sync_lines.push_str(&d.sync);
            } else {
                sync_lines.push_str(&components::emit_sync_com(reg, doc, n, &field));
            }
        } else {
            sync_lines.push_str(&components::emit_sync_com(reg, doc, n, &field));
        }
    }
    // the controls' pointer, focus and keyboard events: one router for
    // every class
    let mut event_items = eventos.items.clone();
    // The form's font size and colour, for ParentFont / ParentColor
    // The inherited controls Makepad draws here read the constants too
    let looked: Vec<&Node> = inherited.iter().chain(emitted).copied().collect();
    let font_consts = crate::targets::shared::look_consts(doc, reg, &looked);
    event_items.push_str(&font_consts);
    event_items.push_str(&crate::targets::shared::face_consts(doc, &font_consts));
    // The form's OnPaint draws on a box under every control (the
    // first child of the body, so the controls are drawn over it)
    if super::layout::handler(root, "on_paint").is_some() {
        components_dsl.insert_str(
            0,
            "                crawrad_form_paint = <CrawradPaintBox> { width: Fill, height: Fill }\n",
        );
        let uses = "use crawrad_runtime_makepad::paint::CrawradPaintBoxWidgetRefExt;\n";
        if !app.uses.contains(uses) {
            app.uses.push_str(uses);
        }
    }
    // The menus, over every control; their press-outside runs
    // before the controls' events
    components_dsl.push_str(&super::menus::dsl(doc, emitted)?);
    if let Some(menus) = super::menus::app_state(doc, emitted)? {
        app.handle.push_str(&menus.handle);
    }
    if let Some(ctl) = super::control_events::control_events(reg, doc, emitted)? {
        // The tooltip, last, so it draws over every control
        components_dsl.push_str(&ctl.dsl);
        app.uses.push_str(&ctl.app.uses);
        app.field.push_str(&ctl.app.field);
        app.handle.push_str(&ctl.app.handle);
        for (needed, item) in [
            (ctl.needs_button, super::form_events::BUTTON),
            (ctl.needs_modifiers, super::form_events::MODIFIERS),
            (ctl.needs_swipe, super::form_events::SWIPE_DIR),
        ] {
            if needed && !event_items.contains(item) {
                event_items.push_str(item);
            }
        }
        if ctl.needs_key && !event_items.contains("fn crawrad_key(") {
            event_items.push_str(&super::form_events::key_match());
        }
    }
    // The form's own Hint, in the same one tooltip
    let mut form_hint_after = String::new();
    if let Some(fh) = super::form_hint::form_hint(reg, doc, emitted)? {
        app.field.push_str(&fh.field);
        if !components_dsl.contains("crawrad_tooltip = <Tooltip>") {
            components_dsl.push_str(super::control_events::TOOLTIP_DSL);
        }
        form_hint_after = fh.after_widgets;
    }
    if components::grid::any_bound_grid_has_hint(doc, emitted)
        && !components_dsl.contains("crawrad_tooltip = <Tooltip>")
    {
        components_dsl.push_str(super::control_events::TOOLTIP_DSL);
    }

    let component_types = components::component_structs(doc, reg);
    // **THE SAME `fraction` AS THE CANVAS.** It is added only when someone calls it:
    // a function nobody calls is `dead_code` in a file the next
    // generation rewrites, and warning there warns someone who cannot fix it.
    // **The `Sdf2d` of the two strokes the framework has no widget to render.**
    //
    // It is the same `use` Makepad's own `CheckBox` writes
    // (`makepad-widgets-1.0.0/src/check_box.rs:11`), and without it the shader does not
    // compile — **silently**, because `live_design!` retains the text and only
    // resolves it at runtime. Measured on 2026-09-18: `Sdf2d::viewport` came out as
    // *"Call not found"* on the application's stderr, the mark simply did not
    // appear, and `cargo build` had completed cleanly.
    //
    // It is added only when someone uses it: `.designer.rs` is a file the user
    // opens and reads.
    let shaders = if usa_shader {
        "    use makepad_draw::shader::std::*;\n"
    } else {
        ""
    };
    let fracao = if usa_fracao {
        crate::targets::compartilhado::trecho_da_geometria("fraction")
    } else {
        String::new()
    };
    let wired_handlers = crate::events::wired_handlers(root, emitted)?;
    // The types the handlers name come from the runtime, one of each for every
    // form, so a function that takes one serves two of them. Only what this
    // form's handlers name comes out — the why is in `crate::events`.
    let mut named = crate::events::named_types(reg, &wired_handlers);
    let mut event_types = String::new();
    if named.remove("Canvas") {
        event_types.push_str(
            "\npub use crawrad_runtime::painting::{Canvas, PaintCommand, RowPiece, TextAlign};\n",
        );
    }
    if !named.is_empty() {
        let named: Vec<&str> = named.into_iter().collect();
        event_types.push_str(&format!(
            "\npub use crawrad_runtime::events::{{{}}};\n",
            named.join(", ")
        ));
    }

    let (base_type, base_init) = match doc.inherits() {
        Some(base) => {
            let base_ident = identificador(base)?;
            let t = crate::tipo_do_form(&base_ident);
            (t.clone(), format!("{t}::default()"))
        }
        None => (
            "FormBase".to_string(),
            format!("FormBase::new({titulo}, {max_w:.1}, {max_h:.1})"),
        ),
    };
    let theme_link = theme_link(root);

    let own_wired_events = crate::events::collect_wired_events(reg, root, emitted)?;
    let has_wired = !own_wired_events.is_empty();

    let base_wired_events = match bases.split_first() {
        Some((b, above)) => reported_events(reg, b, above)?,
        None => Vec::new(),
    };
    let base_has_wired = !base_wired_events.is_empty();

    // The programmer's data is declared in their own file, another module:
    // the designer names it from there (#372).
    let data_use = format!(
        "use crate::{}::{form_type}Data;\n",
        identificador(root.name())?
    );
    let base_use = match doc.inherits() {
        Some(base_name) => {
            let base_id = identificador(base_name)?;
            let base_type = crate::tipo_do_form(&base_id);
            // the `Fired` type is named by an override's match arm, and by
            // the `Base` variant of a base that reports its base's events up
            if crate::events::overrides_base(doc, &base_wired_events) || (is_base && base_has_wired)
            {
                format!("use crate::{base_id}_designer::{{{base_type}, {base_type}Fired}};\n")
            } else {
                format!("use crate::{base_id}_designer::{base_type};\n")
            }
        }
        None => String::new(),
    };

    let (fired_enum, metodos_form, base_reporting_actions, reported) = if is_base
        && (has_wired || base_has_wired)
    {
        let mut rewritten = Vec::new();
        let mut used = std::collections::BTreeSet::new();
        let reporting_actions = crate::events::rewrite_statement_calls(
            &actions,
            form_type,
            &own_wired_events,
            "self.form.",
            reg,
            &mut used,
            &mut rewritten,
        );
        if !rewritten.is_empty() || base_has_wired {
            let mut rep_act = reporting_actions.replace("self.ui.", "ui.");
            rep_act = rep_act.replace("self.form.", "self.");
            // A base that inherits reports its base's events up too,
            // wrapped, so a form further down can still override them
            if base_has_wired {
                rep_act.insert_str(
                    0,
                    &format!(
                        "        for fired in self.base.handle_actions_reporting(ui, actions) {{\n\
                         \x20           crawrad_fired.push({form_type}Fired::Base(fired));\n\
                         \x20       }}\n"
                    ),
                );
            }
            let actions_p_rep = if rep_act.trim().is_empty() {
                "_actions"
            } else {
                "actions"
            };
            let handle_actions_reporting = format!(
                "    /// Processes actions and returns events that fired during this pass.\n\
                 \x20   pub fn handle_actions_reporting(&mut self, ui: &WidgetRef, {actions_p_rep}: &Actions) -> Vec<{form_type}Fired> {{\n\
                 \x20       let mut crawrad_fired = Vec::new();\n\
                 {rep_act}\
                 \x20       crawrad_fired\n\
                 \x20   }}\n"
            );
            let base_arm = match base_has_wired {
                true => crate::events::base_arm(doc, form_type, &base_type, &base_wired_events)?,
                false => String::new(),
            };
            let dispatch = crate::events::emit_dispatch(form_type, &rewritten, &base_arm);
            let base_path = doc
                .inherits()
                .map(|b| identificador(b).map(|id| format!("crate::{id}_designer::{base_type}")))
                .transpose()?;
            let nested = match &base_path {
                Some(path) if base_has_wired => {
                    crate::events::nest_base_events(doc, path, &base_wired_events)
                }
                _ => Vec::new(),
            };
            let base_variant = base_has_wired.then_some(base_type.as_str());
            (
                crate::events::emit_fired_enum(form_type, &rewritten, base_variant),
                format!(
                    "\nimpl {form_type} {{\n\
                     {handle_actions_reporting}\
                     {dispatch}\
                     }}\n"
                ),
                true,
                rewritten.into_iter().chain(nested).collect(),
            )
        } else {
            (String::new(), String::new(), false, Vec::new())
        }
    } else {
        (String::new(), String::new(), false, Vec::new())
    };

    let base_actions = if base_has_wired {
        crate::events::base_dispatch(
            doc,
            &base_type,
            &base_wired_events,
            "self.form",
            "self.form.base",
            "self.form.base.handle_actions_reporting(&self.ui, actions)",
        )?
    } else {
        String::new()
    };

    let app_actions = if base_reporting_actions {
        // the reporting pass already brings the base's events, wrapped
        "        let crawrad_fired = self.form.handle_actions_reporting(&self.ui, actions);\n\
         \x20       for fired in crawrad_fired {\n\
         \x20           self.form.dispatch(fired);\n\
         \x20       }\n"
            .to_string()
    } else if base_has_wired {
        format!("{base_actions}{actions}")
    } else {
        actions.clone()
    };

    // A form with nothing to dispatch still has to implement `handle_actions`,
    // and the parameter it does not read is a warning the user cannot fix —
    // the designer is rewritten on the next generation. Measured on a form
    // with the key and mouse events wired and no `OnClick`: one warning, and
    // it was this one.
    let actions_param = if app_actions.trim().is_empty() {
        "_actions"
    } else {
        "actions"
    };

    // a derived form's base is `Base::default()` too: with nothing of its own
    // the impl would be the derivable one clippy refuses
    let (derive_default, impl_default) = match doc.inherits().is_some() && default_fields.is_empty()
    {
        true => ("#[derive(Default)]\n", String::new()),
        false => (
            "",
            format!(
                "impl Default for {form_type} {{\n\
                 \x20   fn default() -> Self {{\n\
                 \x20       Self {{\n\
                 \x20           base: {base_init},\n\
                 {default_fields}\
                 \x20           data: Default::default(),\n\
                 \x20       }}\n\
                 \x20   }}\n\
                 }}\n"
            ),
        ),
    };
    let ui_dsl = if is_main {
        let screen_host_dsl = if has_screen_host {
            "                crawrad_screen_host = <CrawradScreenHost> {}\n"
        } else {
            ""
        };
        let toast_overlay_dsl = if has_toast {
            "                crawrad_toast_overlay = <CrawradToastOverlay> {}\n"
        } else {
            ""
        };
        let caption_bar = caption_bar::dsl(&titulo);
        format!(
            "        ui: <Window> {{\n\
             \x20           window: {{inner_size: vec2({max_w:.1}, {max_h:.1}), title: {titulo}}},\n\
             \x20           // THE TITLE BAR IS DRAWN BY MAKEPAD ITSELF, and it\n\
             \x20           // starts out saying \"Makepad\"\n\
             \x20           // (`makepad-widgets-1.0.0/src/window.rs:33`). Without this line the\n\
             \x20           // user's app opens with the framework's name written\n\
             \x20           // on top — and the `title:` above does not reach it: that is\n\
             \x20           // the SYSTEM title, this is the label Makepad paints.\n\
             \x20           // `margin: 0`: Makepad's label has a 100 px left margin; in a narrow\n\
             \x20           // window it leaves no room and the title is not drawn at all.\n\
             \x20           {caption_bar}\n\
             \x20           pass: {{clear_color: {bg_color}}},\n\
             \x20           body = <View> {{\n\
             \x20               flow: Overlay,\n\
             \x20               width: Fill, height: Fill,\n\
             \x20               show_bg: true,\n\
             \x20               draw_bg: {{ color: {bg_color} }},\n\
             \x20               scroll_bars: <ScrollBars> {{\n\
             \x20                   show_scroll_x: false,\n\
             \x20                   show_scroll_y: true,\n\
             \x20               }}\n\
             \n\
             {components_dsl}\
             {screen_host_dsl}\
             {toast_overlay_dsl}\
             \x20               crawrad_message_dialog = <CrawradMessageDialog> {{}}\n\
             \x20           }}\n\
             \x20       }}"
        )
    } else {
        format!(
            "        ui: <View> {{\n\
             \x20           flow: Overlay,\n\
             \x20           width: Fill, height: Fill,\n\
             \x20           show_bg: {show_bg},\n\
             \x20           draw_bg: {{ color: {bg_color} }},\n\
             \x20           scroll_bars: <ScrollBars> {{\n\
             \x20               show_scroll_x: false,\n\
             \x20               show_scroll_y: true,\n\
             \x20           }}\n\
             \n\
             {components_dsl}\
             \x20       }}"
        )
    };
    let push_method = if is_main {
        String::new()
    } else {
        let push = if frameless(root) {
            "push_frameless"
        } else {
            "push"
        };
        format!(
            "\nimpl {form_type} {{\n\
             \x20   /// Pushes this form onto the screen stack over the current screen.\n\
             \x20   pub fn push(self) {{\n\
             \x20       let title = self.base().title.clone();\n\
             \x20       let width = self.base().width;\n\
             \x20       let height = self.base().height;\n\
             \x20       crawrad_runtime::screens::{push}(Box::new(self), title, width, height);\n\
             \x20   }}\n\
             \n\
             \x20   /// Shows this form inside `panel`, a Panel of the main form named as in the\n\
             \x20   /// Object Inspector. It fills the panel and replaces the form shown there.\n\
             \x20   pub fn show_in(self, panel: &str) {{\n\
             \x20       let title = self.base().title.clone();\n\
             \x20       let size = (self.base().width, self.base().height);\n\
             \x20       crawrad_runtime::screens::show_in(panel, Box::new(self), title, size);\n\
             \x20   }}\n\
             }}\n"
        )
    };
    let sync_dialog_line = if is_main {
        "        crawrad_runtime_makepad::dialogs::sync_message_dialog(cx, &self.ui.view(id!(crawrad_message_dialog)));\n"
    } else {
        ""
    };
    // Once the window is gone nothing is drawn: an `OnPaint` would run on what
    // `OnClose` has already let go
    let closed = if eventos.field.contains("crawrad_closed") {
        "        if self.crawrad_closed {\n            return;\n        }\n"
    } else {
        ""
    };
    // A tick that changes nothing the controls show draws nothing. Handing the widgets
    // what they already have would draw them all again
    let ticked = match components::timer::state_body(doc, reg, emitted, !inherited.is_empty())? {
        None => String::new(),
        Some(body) => {
            let boxes = emitted.iter().map(|n| components::paint_box::paint(n));
            let boxes = boxes.collect::<Result<String, _>>()?;
            format!(
                "    /// What the controls show now; `None` when it cannot be told.\n\
                 \x20   fn crawrad_state(&self) -> Option<u64> {{\n{body}    }}\n\
                 \x20   /// After an `OnTimer`: draws the form again if it changed since `before`.\n\
                 \x20   fn crawrad_ticked(&mut self, cx: &mut Cx, before: Option<u64>) {{\n{closed}\
                 \x20       if before.is_none() || self.crawrad_state() != before {{\n\
                 \x20           self.sync_ui(cx);\n\
                 {else_paint}\
                 \x20       }}\n\
                 \x20   }}\n",
                else_paint = match boxes.is_empty() {
                    true => String::new(),
                    false => format!("        }} else {{\n{boxes}"),
                },
            )
        }
    };
    let handle_dialog_actions_line = if is_main {
        format!(
            "        crawrad_runtime_makepad::dialogs::handle_dialog_actions(cx, &self.ui.view(id!(crawrad_message_dialog)), {actions_param});\n"
        )
    } else {
        String::new()
    };
    let secondary_live_register: String = if has_screen_host {
        secondary_forms
            .iter()
            .map(|sec| format!("        crate::{sec}_designer::live_design(cx);\n"))
            .collect()
    } else {
        String::new()
    };
    // Makepad expands only the live files the main one reaches through `use`: a
    // form it does not import has no definition when it is pushed. Each secondary
    // form exports one name for that, since a glob would bring a second `App`.
    let screen_links: String = if has_screen_host {
        secondary_forms
            .iter()
            .map(|sec| {
                let link = format!("{}Screen", crate::tipo_do_form(sec));
                format!("    use crate::{sec}_designer::{link};\n")
            })
            .collect()
    } else if is_main {
        String::new()
    } else {
        format!("\n    pub {form_type}Screen = <View> {{}}\n")
    };
    // Only the application registers the widgets, the fonts and the theme:
    // Makepad panics on a live file registered twice.
    let live_register = if is_main {
        format!(
            "impl LiveRegister for App {{\n\
             \x20   fn live_register(cx: &mut Cx) {{\n\
             \x20       makepad_widgets::live_design(cx);\n\
             {theme_link}\
             \x20       crawrad_runtime_makepad::live_design(cx);\n\
             {secondary_live_register}\
             \x20   }}\n\
             }}\n"
        )
    } else {
        "impl LiveRegister for App {}\n".to_string()
    };
    let screen_factory = if has_screen_host {
        let mut arms = String::new();
        for sec in secondary_forms {
            let sec_type = crate::tipo_do_form(sec);
            arms.push_str(&format!(
                "    if pushed.form.is::<crate::{sec}_designer::{sec_type}>() {{\n\
                 \x20       return crawrad_runtime_makepad::screens::open(\n\
                 \x20           cx,\n\
                 \x20           pushed,\n\
                 \x20           |app: &mut crate::{sec}_designer::App, form| app.form = *form,\n\
                 \x20       );\n\
                 \x20   }}\n"
            ));
        }
        format!(
            "\nfn crawrad_create_screen(\n\
             \x20   cx: &mut Cx,\n\
             \x20   pushed: crawrad_runtime::screens::PushedForm,\n\
             ) -> Option<crawrad_runtime_makepad::screens::ActiveScreen> {{\n\
             {arms}\
             \x20   None\n\
             }}\n"
        )
    } else {
        String::new()
    };
    // who had the keyboard is told that nobody has it now
    let active_control = if eventos.handle.contains("self.crawrad_focus") {
        super::tab_order::and_leave(&active_control)
    } else {
        active_control
    };
    let focus_after = super::tab_order::release_disabled_call(reg, doc, emitted) + &active_control;
    let cursor_after = super::cursor::after_widgets(reg, doc, emitted, has_screen_host)?;
    let app_handle = app.handle;
    let event_handle = eventos.handle;
    let app_impl = if is_main {
        // Back closes an open drop-down list before anything else hears it
        let list_back = if has_screen_host
            || emitted
                .iter()
                .any(|n| matches!(n.class.as_str(), "ComboBox" | "MultiSelect"))
        {
            "        if crawrad_runtime_makepad::drop_list::handle_back(cx, event) {\n\
             \x20           return;\n\
             \x20       }\n"
        } else {
            ""
        };
        let screen_route_before = if has_screen_host {
            "        let crawrad_screens = self.ui.crawrad_screen_host(id!(crawrad_screen_host));\n\
             \x20       crawrad_screens.drain_requests(cx, crawrad_create_screen);\n\
             \x20       crawrad_runtime_makepad::pages::show_requested(cx, &self.ui, crawrad_create_screen);\n\
             \x20       if crawrad_screens.has_screens() {\n\
             \x20           if event.back_pressed() {\n\
             \x20               crawrad_screens.handle_back(cx);\n\
             \x20               crawrad_screens.drain_requests(cx, crawrad_create_screen);\n\
             \x20               return;\n\
             \x20           }\n\
             \x20           if crawrad_screens.handle_escape(cx, event) {\n\
             \x20               crawrad_screens.drain_requests(cx, crawrad_create_screen);\n\
             \x20               return;\n\
             \x20           }\n\
             \x20           if !crawrad_runtime::dialogs::is_dialog_open()\n\
             \x20               && crawrad_runtime_makepad::screens::is_input_event(event)\n\
             \x20           {\n\
             \x20               crawrad_screens.handle_input_event(cx, event);\n\
             \x20               crawrad_screens.drain_requests(cx, crawrad_create_screen);\n\
             \x20               return;\n\
             \x20           }\n\
             \x20       }\n\
             \x20       // Not only with a screen open: the last one is still sliding out\n\
             \x20       // after it left the stack.\n\
             \x20       if !crawrad_runtime_makepad::screens::is_input_event(event) {\n\
             \x20           crawrad_screens.handle_background_event(cx, event);\n\
             \x20       }\n"
                .to_string()
                + &super::form_events::turns(root)?
        } else {
            String::new()
        };
        let screen_route_after = if has_screen_host {
            "        crawrad_screens.drain_requests(cx, crawrad_create_screen);\n\
             \x20       crawrad_runtime_makepad::pages::show_requested(cx, &self.ui, crawrad_create_screen);\n"
        } else {
            ""
        };
        // A press on the toast is the toast's, whatever is under it.
        let toast_input = if has_toast {
            let to_screen = if has_screen_host {
                "            let top = self.ui.crawrad_screen_host(id!(crawrad_screen_host));\n\
                 \x20           if crawrad_runtime::toast::has_pending_actions() && top.has_screens() {\n\
                 \x20               top.dispatch_toast_actions(cx);\n\
                 \x20           }\n"
            } else {
                ""
            };
            format!(
                "        if self.ui.crawrad_toast_overlay(id!(crawrad_toast_overlay)).handle_input(cx, event) {{\n\
                 {to_screen}\
                 \x20           if crawrad_runtime::toast::has_pending_actions() {{\n\
                 \x20               self.handle_actions(cx, &[]);\n\
                 \x20           }}\n\
                 \x20           return;\n\
                 \x20       }}\n"
            )
        } else {
            String::new()
        };
        let toast_route = if has_toast {
            let main_inset_expr = tab_bar_height_expr(&tab_bar_fields);
            let inset_expr = if has_screen_host {
                format!(
                    "if crawrad_screens.has_screens() {{ crawrad_screens.top_bottom_inset() }} else {{ {main_inset_expr} }}"
                )
            } else {
                main_inset_expr
            };
            let dispatch_pushed_toast = if has_screen_host {
                "        if crawrad_runtime::toast::has_pending_actions() && crawrad_screens.has_screens() {\n\
                 \x20           crawrad_screens.dispatch_toast_actions(cx);\n\
                 \x20       }\n"
            } else {
                ""
            };
            format!(
                "        let crawrad_toast = self.ui.crawrad_toast_overlay(id!(crawrad_toast_overlay));\n\
                 \x20       crawrad_toast.handle_timer(cx, event);\n\
                 \x20       let crawrad_toast_inset = {inset_expr};\n\
                 \x20       crawrad_toast.drain_requests(cx, crawrad_toast_inset);\n\
                 {dispatch_pushed_toast}\
                 \x20       if crawrad_runtime::toast::has_pending_actions() {{\n\
                 \x20           self.handle_actions(cx, &[]);\n\
                 \x20       }}\n"
            )
        } else {
            String::new()
        };
        format!(
            "impl AppMain for App {{\n\
             \x20   fn handle_event(&mut self, cx: &mut Cx, event: &Event) {{\n\
             \x20       if self.initial_sync {{\n\
             \x20           self.initial_sync = false;\n\
             {light_page_call}\
             {on_create_call}\
             \x20           self.sync_ui(cx);\n\
             \x20       }}\n\
             \x20       if crawrad_runtime_makepad::dialogs::handle_dialog_key(cx, &self.ui.view(id!(crawrad_message_dialog)), event) {{\n\
             \x20           // An open box takes what the person does. Its answer: a\n\
             \x20           // MessageDialog's reaches `modal_result`/`OnClose` in this pass\n\
             \x20           self.handle_actions(cx, &[]);\n\
             \x20           return;\n\
             \x20       }}\n\
             {toast_input}\
             {list_back}\
             {screen_route_before}\
             {text_box_enter}\
             {app_handle}\
             {event_handle}\
             \x20       self.match_event(cx, event);\n\
             {before_widgets}\
             \x20       self.ui.handle_event(cx, event, &mut Scope::empty());\n\
             {focus_after}\
             {cursor_after}\
             {form_hint_after}\
             {screen_route_after}\
             {toast_route}\
             \x20   }}\n\
             }}"
        )
    } else {
        let bottom_tab_bar_method = if tab_bar_fields.is_empty() {
            String::new()
        } else {
            let expr = tab_bar_height_expr(&tab_bar_fields);
            format!(
                "    fn bottom_tab_bar_height(&self) -> f64 {{\n\
                 \x20       {expr}\n\
                 \x20   }}\n"
            )
        };
        let dispatch_toast_method = if emitted.iter().any(|n| n.class == "Toast") {
            "    fn dispatch_toast_actions(&mut self, cx: &mut Cx) {\n\
             \x20       self.handle_actions(cx, &[]);\n\
             \x20   }\n"
        } else {
            ""
        };
        let back_body = match &eventos.back {
            Some(f) => format!(
                "    fn handle_back(&mut self, cx: &mut Cx) -> bool {{\n\
                 \x20       self.form.{f}();\n\
                 \x20       self.sync_ui(cx);\n\
                 \x20       true\n\
                 \x20   }}\n"
            ),
            None => "    fn handle_back(&mut self, _cx: &mut Cx) -> bool {\n        false\n    }\n"
                .to_string(),
        };
        format!(
            "impl crawrad_runtime_makepad::screens::ScreenApp for App {{\n\
             \x20   fn init(&mut self, cx: &mut Cx) {{\n\
             \x20       if self.initial_sync {{\n\
             \x20           self.initial_sync = false;\n\
             {on_create_call}\
             \x20           self.sync_ui(cx);\n\
             \x20       }}\n\
             \x20   }}\n\
             \x20   fn sync_ui(&mut self, cx: &mut Cx) {{\n\
             \x20       self.sync_ui(cx);\n\
             \x20   }}\n\
             \x20   fn handle_event(&mut self, cx: &mut Cx, event: &Event) {{\n\
             {text_box_enter}\
             {app_handle}\
             {event_handle}\
             \x20       self.match_event(cx, event);\n\
             {before_widgets}\
             \x20       self.ui.handle_event(cx, event, &mut Scope::empty());\n\
             {focus_after}\
             {cursor_after}\
             {form_hint_after}\
             \x20   }}\n\
             {back_body}\
             \x20   fn wants_close(&self) -> bool {{\n\
             \x20       self.form.modal_result() != ModalResult::None\n\
             \x20   }}\n\
             \x20   fn ui(&self) -> &WidgetRef {{\n\
             \x20       &self.ui\n\
             \x20   }}\n\
             {bottom_tab_bar_method}\
             {dispatch_toast_method}\
             }}"
        )
    };
    let is_pushed_const = if has_appbar {
        format!("const CRAWRAD_IS_PUSHED_SCREEN: bool = {};\n", !is_main)
    } else {
        String::new()
    };
    let code = format!(
        "// Generated by CrawRAD - do not edit this file directly.\n\
         //\n\
         // Native Makepad designer generated from visual form.\n\
         \n\
         use makepad_widgets::*;\n\
         use crawrad_runtime::prelude::*;\n\
         {data_use}\
         {base_use}\
         {app_uses}\
         {is_pushed_const}\
         {event_types}\
         {event_items}\
         {component_types}\n\
         {fired_enum}\
         {fracao}\
         live_design! {{\n\
         \x20   link widgets;\n\
         \x20   use link::widgets::*;\n\
         \x20   use link::theme::*;\n\
         {screen_links}\
         {shaders}\
         \n\
         \x20   // the bold and italic fonts, loaded with the application\n\
         \x20   AppFaces = <CrawradFaces> {{}}\n\
         \n\
         \x20   App = {{{{App}}}} {{\n\
         {ui_dsl}\n\
         \x20   }}\n\
         }}\n\
         \n\
         #[derive(Live, LiveHook)]\n\
         pub struct App {{\n\
         \x20   #[live]\n\
         \x20   pub ui: WidgetRef,\n\
         \x20   #[rust]\n\
         \x20   pub form: {form_type},\n\
         \x20   #[rust(true)]\n\
         \x20   pub initial_sync: bool,\n\
         {event_field}\
         {app_field}\
         }}\n\
         \n\
         impl App {{\n\
         \x20   pub fn sync_ui(&mut self, cx: &mut Cx) {{\n\
         {closed}\
         {place_sync}\
         {sync_lines}\
         {sync_dialog_line}\
         {caption_sync}\
         \x20       self.ui.redraw(cx);\n\
         \x20   }}\n\
         {ticked}\
         {place_method}\
         }}\n\
         \n\
         {place_table}\
         {dataset_types}\
         {schema_checks}\
         {derive_default}\
         pub struct {form_type} {{\n\
         \x20   pub base: {base_type},\n\
         {fields}\
         \x20   pub data: {form_type}Data,\n\
         }}\n\
         \n\
         impl std::ops::Deref for {form_type} {{\n\
         \x20   type Target = {base_type};\n\
         \x20   fn deref(&self) -> &Self::Target {{\n\
         \x20       &self.base\n\
         \x20   }}\n\
         }}\n\
         \n\
         impl std::ops::DerefMut for {form_type} {{\n\
         \x20   fn deref_mut(&mut self) -> &mut Self::Target {{\n\
         \x20       &mut self.base\n\
         \x20   }}\n\
         }}\n\
         \n\
         impl Form for {form_type} {{\n\
         \x20   fn base(&self) -> &FormBase {{\n\
         \x20       self.base.base()\n\
         \x20   }}\n\
         \x20   fn base_mut(&mut self) -> &mut FormBase {{\n\
         \x20       self.base.base_mut()\n\
         \x20   }}\n\
         }}\n\
         \n\
         {impl_default}\
         {push_method}\
         {metodos_form}\
         {language_impl}\
         \n\
         {live_register}\
         \n\
         impl MatchEvent for App {{\n\
         \x20   fn handle_actions(&mut self, cx: &mut Cx, {actions_param}: &Actions) {{\n\
         {handle_dialog_actions_line}\
         {app_actions}\
         \x20       self.sync_ui(cx);\n\
         \x20   }}\n\
         }}\n\
         {screen_factory}\n\
         {app_impl}\n\
         {app_main_call}",
        app_main_call = if is_main { "\napp_main!(App);\n" } else { "" },
        caption_sync = super::language::caption_sync_line(is_main, root),
        language_impl =
            super::language::set_language_impl(doc, reg, root, form_type, emitted, base)?,
        event_items = event_items,
        event_field = eventos.field,
        app_uses = app.uses,
        app_field = app.field,
        schema_checks = crate::schema_check::checks_code(doc),
    );

    // `crawrad_runtime::prelude` carries a `KeyCode` of its own, so a
    // `KeyCode::` the file names (the key match, the Tab call, the Memo's
    // WantTabs) is ambiguous between the two globs. Makepad's is the one meant,
    // and it is imported by name — decided on the whole file, since those uses
    // come from more places than the payload types.
    let code = if code.contains("KeyCode::") {
        code.replacen(
            "use crawrad_runtime::prelude::*;\n",
            "use crawrad_runtime::prelude::*;\nuse makepad_widgets::KeyCode;\n",
            1,
        )
    } else {
        code
    };
    Ok((
        crate::targets::shared::with_show_hint_const(doc, code),
        reported,
    ))
}

/// Adds `does` to what happens the first time the window tells its size, and `flag`,
/// the field that says it was done.
fn once_with_its_size(app: &mut super::components::codegen::AppState, flag: &str, does: &str) {
    app.field
        .push_str(&format!("    #[rust]\n    pub {flag}: bool,\n"));
    app.handle.push_str(&format!(
        "        if let Event::WindowGeomChange(e) = event && !self.{flag} {{\n\
         \x20           self.{flag} = true;\n\
         \x20           {does}\n\
         \x20       }}\n",
    ));
}

#[note("targets-makepad-form-theme-link")]
fn theme_link(root: &Node) -> &'static str {
    match page_light(root) {
        PageLight::Always => "        cx.link(live_id!(theme), live_id!(crawrad_theme_light));\n",
        PageLight::InBrowser => {
            "        #[cfg(target_arch = \"wasm32\")]\n\
             \x20       cx.link(live_id!(theme), live_id!(crawrad_theme_light));\n\
             \x20       #[cfg(not(target_arch = \"wasm32\"))]\n\
             \x20       cx.link(live_id!(theme), live_id!(crawrad_theme_dark));\n"
        }
        // The dark copy, not makepad's own: its code font is not the GPL one.
        PageLight::Never => "        cx.link(live_id!(theme), live_id!(crawrad_theme_dark));\n",
    }
}

/// Whether the form has no title bar and no border (`bsNone`).
fn frameless(root: &Node) -> bool {
    matches!(root.props.get("border_style"), Some(crawrad_ir::Value::Enum(s)) if s == "bsNone")
}

/// Whether `root` paints a background: a frameless form with no `color` of its own
/// shows only what it holds, so that its panel can have round corners.
fn paints_background(root: &Node) -> bool {
    !frameless(root)
        || matches!(root.props.get("color"), Some(crawrad_ir::Value::Color(c)) if c.a > 0)
}

/// When the form is painted light.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PageLight {
    /// `thLight`: everywhere.
    Always,
    /// `thSystem`: in the browser (a web project), where a page is white.
    InBrowser,
    /// `thDark`.
    Never,
}

/// **The colour the form paints behind everything.**
///
/// Its own `Color` when it has one, a white page when the form is declared
/// light, and the theme's otherwise. It is a function because two callers need
/// the same answer: the form itself, and the floating label of #33, which has
/// to paint over the field's top border in the colour of whatever is behind
/// the field.
#[note("targets-makepad-form-form-background")]
pub fn form_background(root: &Node) -> String {
    match root.props.get("color") {
        Some(crawrad_ir::Value::Color(c)) if c.a > 0 => {
            crate::targets::shared::dsl_colour(&c.to_hex())
        }
        _ => {
            if page_light(root) == PageLight::Always {
                "#ffffff".to_string()
            } else {
                drawing::FORM_BG_COLOR.to_string()
            }
        }
    }
}

/// **What is painted BEHIND this control** (#33).
///
/// The nearest container that paints its own background wins; if none does,
/// the form's own colour does. That is not a guess about RAD semantics but the
/// rule the house already states in
/// [`crate::targets::shared::parenting::paints_own_background`]: with
/// `ParentColor` on, a control paints NOTHING and whatever is behind it shows
/// through, at any depth.
///
/// The floating label of #33 needs it because its patch of background CUTS
/// the field's top border, and a patch in the wrong colour is worse than no
/// patch at all.
#[note("targets-makepad-form-background-behind")]
pub fn background_behind(doc: &Document, node_id: &str) -> String {
    for ancestor in doc.ancestors(node_id) {
        let Some(n) = doc.node(&ancestor) else {
            continue;
        };
        // The question is NOT the RAD `ParentColor` one. A `Panel` with
        // `ParentColor` on still paints its own chrome in the generated app,
        // and a field on it has THAT behind it -- measured in pixels on
        // 06/12/2026, when the patch came out #242424 over a purple panel.
        // So the class answers, with the same constant its emitter writes.
        if let Some(codegen) = super::components::for_class(&n.class)
            && let Some(fill) = codegen.fills_background(n)
        {
            return fill;
        }
    }
    match doc.node(&doc.root) {
        Some(root) => form_background(root),
        None => drawing::FORM_BG_COLOR.to_string(),
    }
}

fn page_light(root: &Node) -> PageLight {
    match root.props.get("theme") {
        Some(crawrad_ir::Value::Enum(s)) if s == "thLight" => PageLight::Always,
        Some(crawrad_ir::Value::Enum(s)) if s == "thDark" => PageLight::Never,
        _ => PageLight::InBrowser,
    }
}

#[note("targets-makepad-form-text-box-enter-call")]
fn text_box_enter_call(emitted: &[&Node]) -> Result<String, Erro> {
    let mut memos = Vec::new();
    let mut edits = Vec::new();
    for n in emitted {
        let enter = super::components::for_class(&n.class).map(|c| c.enter_key());
        let into = match enter {
            Some(super::components::EnterKey::BreaksLine) => &mut memos,
            Some(super::components::EnterKey::Swallowed) => &mut edits,
            _ => continue,
        };
        let field = identificador(n.name())?;
        let text = super::components::text_path(n, &field);
        into.push(format!("self.ui.widget(id!({text}))"));
    }
    if memos.is_empty() && edits.is_empty() {
        return Ok(String::new());
    }
    Ok(format!(
        "        let text_box_key = crawrad_runtime_makepad::keys::text_box_enter(cx, &[{}], &[{}], event);\n\
         \x20       let event = text_box_key.as_ref().unwrap_or(event);\n",
        memos.join(", "),
        edits.join(", ")
    ))
}

fn tab_bar_height_expr(fields: &[String]) -> String {
    if fields.is_empty() {
        return "0.0".to_string();
    }
    let cond = fields
        .iter()
        .map(|f| format!("self.form.{f}.visible"))
        .collect::<Vec<_>>()
        .join(" || ");
    format!("if {cond} {{ 56.0 }} else {{ 0.0 }}")
}

#[cfg(test)]
#[path = "../../test/text_box_enter/test.rs"]
mod text_box_enter_tests;

#[cfg(test)]
#[path = "../../test/text_input_flags/test.rs"]
mod text_input_flags_tests;

#[cfg(test)]
#[path = "../../test/screens_makepad/test.rs"]
mod screens_makepad_tests;
