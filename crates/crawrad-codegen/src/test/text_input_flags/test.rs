//! **A password field never shows the password; a read-only one cannot be
//! edited**: `password_char` and `readonly` reach the Makepad
//! `TextInput` — in its DSL and, at run time, in the sync.

use crawrad_ir::Value;

/// One control on the test form: its class, its name and the props it gets.
type Control<'a> = (&'a str, &'a str, &'a [(&'a str, Value)]);

/// The generated designer of a form with these controls.
fn designer(controls: &[Control]) -> String {
    let r = crawrad_registry::Registry::builtin();
    let mut d = crawrad_ir::Document::new("form_main", "Form");
    d.node_mut("form_main")
        .expect("the root")
        .set_rect(crawrad_ir::Rect::new(0.0, 0.0, 640.0, 480.0));
    for (i, &(class, name, props)) in controls.iter().enumerate() {
        let id = format!("n{i}");
        let at = crawrad_ir::Rect::new(8.0, 8.0 + 40.0 * i as f32, 200.0, 32.0);
        let mut n = r
            .instantiate(class, &id, at)
            .expect("the catalogue's class");
        n.set_name(name);
        for (key, value) in props.iter() {
            n.props.insert(key.to_string(), value.clone());
        }
        d.add_child("form_main", n).unwrap();
    }
    d.validate().unwrap();
    let root = d.node("form_main").unwrap();
    let nodes: Vec<_> = (0..controls.len())
        .map(|i| d.node(&format!("n{i}")).unwrap())
        .collect();
    super::form_designer_rs(&d, &r, root, "FormMain", &nodes).unwrap()
}

/// The DSL block of widget `name` in the generated code.
fn block<'a>(code: &'a str, name: &str) -> &'a str {
    let start = code
        .find(&format!("{name} = <CrawradTextField>"))
        .expect(name);
    let end = start + code[start..].find("\n            }").expect("its end");
    &code[start..end]
}

#[test]
fn a_password_edit_is_masked_and_a_plain_one_is_not() {
    let code = designer(&[
        (
            "Edit",
            "edt_pass",
            &[("password_char", Value::Str("*".into()))],
        ),
        ("Edit", "edt_name", &[]),
    ]);
    assert!(
        block(&code, "edt_pass").contains("is_password: true"),
        "{code}"
    );
    assert!(!block(&code, "edt_name").contains("is_password"), "{code}");
    // at run time: a password_char set or cleared by the form's code follows
    assert!(code.contains("let masked = !self.form.edt_pass.password_char.is_empty();"));
    assert!(code.contains("ti.set_is_password(cx, masked);"));
}

#[test]
fn read_only_reaches_the_edit_and_the_memo() {
    let code = designer(&[
        ("Edit", "edt_ro", &[("readonly", Value::Bool(true))]),
        ("Memo", "mmo_ro", &[("readonly", Value::Bool(true))]),
        ("Memo", "mmo_rw", &[]),
    ]);
    assert!(
        block(&code, "edt_ro").contains("is_read_only: true"),
        "{code}"
    );
    assert!(
        block(&code, "mmo_ro").contains("is_read_only: true"),
        "{code}"
    );
    assert!(!block(&code, "mmo_rw").contains("is_read_only"), "{code}");
    // the Memo keeps `readonly` as a field, so the form's code can change it.
    // `enabled` is NOT folded in: a read-only box keeps the focus, the caret
    // and the selection and refuses only the edit, while a disabled one
    // refuses the keyboard altogether. Folding them made `enabled = false`
    // and `readonly = true` produce the same control, which leaves one of
    // the two properties decorative.
    for field in ["mmo_ro", "edt_ro"] {
        let rule = format!("let read_only = self.form.{field}.readonly;");
        assert!(code.contains(&rule), "{rule}\n{code}");
        let folded = format!("self.form.{field}.readonly || !self.form.{field}.enabled");
        assert!(!code.contains(&folded), "{folded}\n{code}");
    }
    assert!(code.contains("ti.set_is_read_only(cx, read_only);"));
    // a Memo has no password_char: its sync never asks for one
    assert!(!code.contains("self.form.mmo_ro.password_char"));
}

/// **A disabled control is dimmed, takes no clicks and fires no event**.
#[test]
fn enabled_reaches_every_widget_and_guards_its_events() {
    let code = designer(&[
        ("Button", "btn_save", &[("enabled", Value::Bool(false))]),
        ("CheckBox", "chk_opt", &[]),
        ("Edit", "edt_name", &[]),
    ]);
    for field in ["btn_save", "chk_opt", "edt_name"] {
        let apply = format!(
            "crawrad_runtime_makepad::enabled::apply(cx, &self.ui, id!({field}), self.form.{field}.enabled);"
        );
        assert!(code.contains(&apply), "{apply}\n{code}");
    }
    // The box is faded by the layer over it alone: twice, it could not be read
    assert!(code.contains("id!(chk_opt_dim)).set_visible"));
    assert!(!code.contains("id!(chk_opt_box), self.form.chk_opt.enabled"));
    // The dispatch: the CheckBox's change reaches the form only while it is
    // enabled AND not read-only. The two ride one seam because for a box the
    // action IS the change, but they are not the same idea: `Enabled` also
    // greys the control out, `ReadOnly` deliberately does not.
    let guard = code
        .find(
            "if self.form.chk_opt.enabled && !self.form.chk_opt.readonly && let Some(_val) = self.ui.check_box(",
        )
        .expect("the guard");
    let change = code
        .find("check_box(id!(chk_opt_box)).changed(actions)")
        .expect("its change");
    assert!(
        guard < change,
        "the change is read outside the guard:\n{code}"
    );
}

/// **A Timer ticks on Makepad**: the `App` keeps its `Ticker`, the sync
/// keeps it in step with `enabled` / `interval_ms`, and its tick calls `OnTimer`.
#[test]
fn a_timer_keeps_a_ticker_and_its_tick_calls_on_timer() {
    let r = crawrad_registry::Registry::builtin();
    let mut d = crawrad_ir::Document::new("form_main", "Form");
    d.node_mut("form_main")
        .expect("the root")
        .set_rect(crawrad_ir::Rect::new(0.0, 0.0, 640.0, 480.0));
    let mut t = r
        .instantiate("Timer", "n0", crawrad_ir::Rect::new(8.0, 8.0, 24.0, 24.0))
        .expect("the catalogue's Timer");
    t.set_name("tmr_tick");
    t.events.insert("on_timer".into(), "tmr_tick_timer".into());
    d.add_child("form_main", t).unwrap();
    d.validate().unwrap();
    let root = d.node("form_main").unwrap();
    let code = super::form_designer_rs(&d, &r, root, "FormMain", &[d.node("n0").unwrap()]).unwrap();
    for want in [
        "use crawrad_runtime_makepad::timer::Ticker as CrawradTicker;",
        "pub tmr_tick_ticker: CrawradTicker,",
        "self.tmr_tick_ticker.sync(cx, self.form.tmr_tick.enabled, self.form.tmr_tick.interval_ms);",
        "if self.tmr_tick_ticker.fired(event) {",
        "self.form.tmr_tick_timer();",
    ] {
        assert!(code.contains(want), "{want}\n{code}");
    }
    // the tick is handled before the widgets see the event
    let handle = &code[code.find("fn handle_event(").expect("handle_event")..];
    assert!(handle.find("fired(event)") < handle.find("self.match_event(cx, event)"));
    // and a tick that changes nothing draws nothing
    assert!(code.contains("state.add(&self.form.tmr_tick);"), "{code}");
    let tick = &handle[..handle.find("self.match_event(").unwrap()];
    assert!(!tick[tick.find("fired(event)").unwrap()..].contains("self.sync_ui(cx)"));

    // what the form paints itself is in none of its controls: each tick draws it
    let painted = d.node_mut("form_main").unwrap();
    painted
        .events
        .insert("on_paint".into(), "form_paint".into());
    painted
        .events
        .insert("on_close".into(), "form_close".into());
    let root = d.node("form_main").unwrap();
    let code = super::form_designer_rs(&d, &r, root, "FormMain", &[d.node("n0").unwrap()]).unwrap();
    assert!(!code.contains("state.add("), "{code}");
    // and after `OnClose` nothing is handed to the widgets, nor painted
    let sync = &code[code.find("pub fn sync_ui(").unwrap()..];
    assert!(
        sync.lines()
            .nth(1)
            .unwrap()
            .contains("if self.crawrad_closed {")
    );
}

/// **A ProgressBar shows its Position**: the bar starts empty in the
/// DSL and the sync fills it, whatever size the control has by then.
#[test]
fn a_progress_bar_is_sized_to_its_position() {
    let code = designer(&[("ProgressBar", "pb_load", &[("position", Value::Int(35))])]);
    let dsl = &code[code.find("pb_load = <View>").expect("its DSL")..];
    let dsl = &dsl[..dsl.find("\n            }").expect("its end")];
    assert!(
        dsl.contains("draw_bg: <CrawradProgressFill>"),
        "never drawn full by the DSL:\n{dsl}"
    );
    for want in [
        "crawrad_runtime_makepad::progress::fraction(",
        "self.form.pb_load.position,",
        "let vertical = self.form.pb_load.orientation == \"Vertical\";",
        "crawrad_runtime_makepad::progress::apply(cx, &self.ui, id!(pb_load), fraction, vertical);",
    ] {
        assert!(code.contains(want), "{want}\n{code}");
    }
}

/// **An Image draws its Picture**: a makepad `<Image>` with the fit the
/// classic RAD switches ask for, the bytes handed over by the sync, and what is
/// shown remembered in the `App`.
#[test]
fn an_image_draws_its_picture_with_the_fit_its_switches_ask_for() {
    let code = designer(&[
        ("Image", "img_plain", &[]),
        (
            "Image",
            "img_fill",
            &[
                ("stretch", Value::Bool(true)),
                ("corner_radius", Value::Int(6)),
            ],
        ),
        (
            "Image",
            "img_fit",
            &[
                ("proportional", Value::Bool(true)),
                ("center", Value::Bool(true)),
            ],
        ),
    ]);
    let block = |name: &str| {
        let s = &code[code.find(&format!("{name} = <View>")).expect(name)..];
        s[..s.find("\n            }").expect("its end")].to_string()
    };
    assert!(
        block("img_plain")
            .contains("img = <CrawradPicture> { width: Fit, height: Fit, fit: Size }")
    );
    assert!(block("img_fill").contains("fit: Stretch"));
    assert!(
        block("img_fit").contains("fit: Smallest")
            && block("img_fit").contains("flow: Overlay, align: { x: 0.5, y: 0.5 }")
    );
    for want in [
        "corner_radius: 6",
        "crawrad_runtime_makepad::picture::round(cx, &self.ui, id!(img_fill), self.form.img_fill.corner_radius);",
        "use crawrad_runtime_makepad::picture::Shown as CrawradPictureShown;",
        "pub img_fit_shown: CrawradPictureShown,",
        "crawrad_runtime_makepad::picture::show(cx, &self.ui, id!(img_fit), self.form.img_fit.picture.bytes(), &mut self.img_fit_shown);",
    ] {
        assert!(code.contains(want), "{want}\n{code}");
    }
}

/// **A ComboBox shows the form's items at run time**: the sync hands
/// them over before the selection and the row limit, to our own widget.
#[test]
fn a_combo_box_hands_its_run_time_items_over_before_the_selection() {
    let code = designer(&[("ComboBox", "cmb_city", &[])]);
    let items = code
        .find("combo_box.set_items(cx, self.form.cmb_city.items.as_slice());")
        .expect("the items handed over");
    let selection = code
        .find("combo_box.set_selected(cx, self.form.cmb_city.selected);")
        .expect("the selection");
    assert!(
        items < selection,
        "the items must go first:
{code}"
    );
    assert!(
        code.contains("combo_box.set_drop_down_count(cx, self.form.cmb_city.drop_down_count);")
    );
    assert!(code.contains("cmb_city = <CrawradComboBox>"), "{code}");
}

/// **A TrackBar is a real slider**: makepad's `Slider` with the range,
/// whole steps and the orientation; the sync moves it, dragging writes the
/// position back.
#[test]
fn a_track_bar_is_a_slider_that_moves_and_reports() {
    let code = designer(&[
        ("TrackBar", "tb_h", &[("position", Value::Int(4))]),
        (
            "TrackBar",
            "tb_v",
            &[("orientation", Value::Enum("Vertical".into()))],
        ),
    ]);
    let block = |name: &str| {
        let s = &code[code.find(&format!("{name} = <SliderMinimal>")).expect(name)..];
        s[..s.find("\n            }").expect("its end")].to_string()
    };
    assert!(
        block("tb_h").contains("min: 0.0, max: 10.0, step: 0.0, default: 4.0"),
        "{}",
        block("tb_h")
    );
    assert!(block("tb_h").contains("axis: Horizontal"));
    assert!(block("tb_v").contains("axis: Vertical"));
    for want in [
        "self.ui.slider(id!(tb_h)).set_value(cx, self.form.tb_h.position as f64);",
        "let Some(_val) = self.ui.slider(id!(tb_h)).slid_by_hand(actions) {",
        "self.form.tb_h.position = _val.round() as i64;",
    ] {
        assert!(code.contains(want), "{want}\n{code}");
    }
}

/// **A disabled control does not keep the keyboard.** Makepad's own
/// `TextInput` takes the key focus on a click without ever consulting
/// `disabled`, so a disabled edit answered with a blinking caret. The form
/// takes the keyboard back after the widgets have had the event -- and it
/// reads the very list the Tab call declared above, so the two can never
/// disagree about which control can hold the keyboard.
#[test]
fn the_form_takes_the_keyboard_back_from_a_disabled_control() {
    let code = designer(&[("Edit", "edt_name", &[]), ("Button", "btn_ok", &[])]);
    let call = "crawrad_runtime_makepad::tab_order::release_disabled(cx, &crawrad_tab);";
    let declared = code
        .find("let crawrad_tab = [")
        .expect("the Tab call declares the list");
    let handled = code
        .find("self.ui.handle_event(cx, event")
        .expect("the widgets get the event");
    let release = code.find(call).unwrap_or_else(|| panic!("{call}\n{code}"));
    // the order is the whole point: taken back BEFORE the widgets, the very
    // click being refused would hand the focus straight back afterwards.
    assert!(
        declared < handled && handled < release,
        "declared, then handled, then released:\n{code}"
    );
}

/// **A clicked link stays a link**: a click gives it the focus, and Makepad's
/// focused, hovered and pressed colours are a plain label's.
#[test]
fn a_link_keeps_its_colour_in_every_state() {
    let code = designer(&[("LinkLabel", "lnk_site", &[])]);
    let dsl = &code[code.find("lnk_site_link = <LinkLabel>").expect("its DSL")..];
    let dsl = &dsl[..dsl.find("text: \"").expect("its caption")];
    for state in ["color", "color_focus", "color_hover", "color_down"] {
        let want = format!("{state}: (CRAWRAD_COLOR_LINK");
        assert_eq!(dsl.matches(&want).count(), 2, "{want}\n{dsl}");
    }
}
