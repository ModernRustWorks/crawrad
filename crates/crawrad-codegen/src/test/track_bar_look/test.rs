use super::*;
use crate::Gerador;
use crawrad_ir::{Document, Node, Rect, Value};
use crawrad_registry::Registry;

fn form_with_track_bar(look: Option<&str>) -> Document {
    let mut doc = Document::new("form_main", "Form");
    {
        let root = doc.node_mut("form_main").expect("form root");
        root.set_rect(Rect::new(0.0, 0.0, 640.0, 480.0));
        root.set_name("form_main");
        root.set_text("Form1");
    }
    let mut tb = Node::new("tb_1", "TrackBar");
    tb.set_name("track_bar1");
    tb.set_rect(Rect::new(10.0, 10.0, 150.0, 32.0));
    if let Some(l) = look {
        tb.props
            .insert("makepad.look".to_string(), Value::Enum(l.to_string()));
    }
    doc.add_child("form_main", tb)
        .expect("add track bar to form");
    doc
}

#[test]
fn each_look_emits_its_own_slider() {
    let doc = Document::new("form_main", "Form");
    let reg = Registry::builtin();

    // 1. Key absent: emits <SliderMinimal>
    let mut node = Node::new("tb_1", "TrackBar");
    node.set_name("tb_1");
    let dsl_absent = TrackBarCodegen
        .emit_dsl(&doc, &reg, &node, 0.0, 0.0, 150.0, 32.0)
        .expect("emit_dsl absent");
    assert!(
        dsl_absent.contains("<SliderMinimal>"),
        "expected <SliderMinimal>, got: {dsl_absent}"
    );

    // 2. Minimal: emits <SliderMinimal>
    node.props.insert(
        "makepad.look".to_string(),
        Value::Enum("Minimal".to_string()),
    );
    let dsl_minimal = TrackBarCodegen
        .emit_dsl(&doc, &reg, &node, 0.0, 0.0, 150.0, 32.0)
        .expect("emit_dsl Minimal");
    assert!(
        dsl_minimal.contains("<SliderMinimal>"),
        "expected <SliderMinimal>, got: {dsl_minimal}"
    );

    // 3. Box: emits <Slider>, and NOT <SliderMinimal> or <SliderRound>
    node.props
        .insert("makepad.look".to_string(), Value::Enum("Box".to_string()));
    let dsl_box = TrackBarCodegen
        .emit_dsl(&doc, &reg, &node, 0.0, 0.0, 150.0, 32.0)
        .expect("emit_dsl Box");
    assert!(
        dsl_box.contains("<Slider>"),
        "expected <Slider>, got: {dsl_box}"
    );
    assert!(
        !dsl_box.contains("<SliderMinimal>"),
        "dsl for Box must not contain <SliderMinimal>: {dsl_box}"
    );
    assert!(
        !dsl_box.contains("<SliderRound>"),
        "dsl for Box must not contain <SliderRound>: {dsl_box}"
    );

    // 4. Round: emits <SliderRound>
    node.props
        .insert("makepad.look".to_string(), Value::Enum("Round".to_string()));
    let dsl_round = TrackBarCodegen
        .emit_dsl(&doc, &reg, &node, 0.0, 0.0, 150.0, 32.0)
        .expect("emit_dsl Round");
    assert!(
        dsl_round.contains("<SliderRound>"),
        "expected <SliderRound>, got: {dsl_round}"
    );
    assert!(
        dsl_round.contains("label_size: 0.0"),
        "the pill must not keep the 75 px label gap: {dsl_round}"
    );
    assert!(
        !dsl_box.contains("label_size"),
        "only the pill needs the label gap closed: {dsl_box}"
    );
}

#[test]
fn the_look_never_becomes_a_state_field() {
    let reg = Registry::builtin();
    let desc = reg.get("TrackBar").expect("TrackBar descriptor");
    let fields = state::fields_of(desc);
    assert!(
        !fields.iter().any(|(name, _)| name.contains("look")),
        "state fields must not contain `look`, got: {fields:?}"
    );
}

#[test]
fn egui_ignores_the_makepad_look() {
    let reg = Registry::builtin();
    let doc_plain = form_with_track_bar(None);
    let doc_round = form_with_track_bar(Some("Round"));

    let out_plain = crate::GeradorRxp
        .gerar(&doc_plain, "app", &reg)
        .expect("generating plain egui form");
    let out_round = crate::GeradorRxp
        .gerar(&doc_round, "app", &reg)
        .expect("generating round egui form");

    let digest_plain = crate::stamp::form_digest(&doc_plain).expect("plain form digest");
    let digest_round = crate::stamp::form_digest(&doc_round).expect("round form digest");
    let normalize = |files: Vec<crate::Arquivo>, digest: &str| -> Vec<crate::Arquivo> {
        files
            .into_iter()
            .map(|mut f| {
                f.conteudo = f.conteudo.replace(digest, "<form-digest>");
                f
            })
            .collect()
    };

    assert_eq!(
        normalize(out_plain, &digest_plain),
        normalize(out_round, &digest_round),
        "egui codegen output must be identical with or without `makepad.look`"
    );
}

/// **A TrackBar shows no value, in any look** (#378): the classic one and
/// Slint's draw none, and Makepad's slider drew its position in a box beside
/// the bar -- raw milliseconds, in the Video Studio's player.
#[test]
fn no_makepad_look_shows_the_value() {
    let doc = Document::new("form_main", "Form");
    let reg = Registry::builtin();
    for look in [None, Some("Box"), Some("Round")] {
        let mut node = Node::new("tb_1", "TrackBar");
        node.set_name("tb_1");
        if let Some(l) = look {
            node.props
                .insert("makepad.look".to_string(), Value::Enum(l.to_string()));
        }
        let dsl = TrackBarCodegen
            .emit_dsl(&doc, &reg, &node, 0.0, 0.0, 150.0, 32.0)
            .expect("emit_dsl");
        assert!(
            dsl.contains("text_input: { width: 0.0, height: 0.0, empty_text"),
            "look {look:?} keeps the value box: {dsl}"
        );
        assert!(
            dsl.contains("color: #0000") && dsl.contains("color_focus: #0000"),
            "look {look:?} draws the value: {dsl}"
        );
    }
}

/// **egui's slider shows no value either** (#378).
#[test]
fn egui_shows_no_value() {
    let reg = Registry::builtin();
    let files = crate::GeradorRxp
        .gerar(&form_with_track_bar(None), "app", &reg)
        .expect("generating the egui form");
    let code: String = files.iter().map(|f| f.conteudo.as_str()).collect();
    let sliders: Vec<&str> = code
        .lines()
        .filter(|l| l.contains("egui::Slider::new("))
        .collect();
    assert!(!sliders.is_empty(), "no slider generated");
    assert!(
        sliders.iter().all(|l| l.contains(".show_value(false)")),
        "a slider shows its value: {sliders:?}"
    );
}

/// **Only a drag moves the bar** (#378): a number typed into the slider's
/// hidden value box (`TextSlide`) is not a change, measured live: it moved
/// the bar before this.
#[test]
fn a_typed_value_does_not_move_the_bar() {
    let doc = Document::new("form_main", "Form");
    let mut node = Node::new("tb_1", "TrackBar");
    node.set_name("tb_1");
    let code = TrackBarCodegen
        .emit_actions(&doc, &node, "tb_1", &[])
        .expect("emit_actions");
    assert!(code.contains(".slid_by_hand(actions)"), "{code}");
    assert!(
        !code.contains(".slided(actions)"),
        "TextSlide still counts: {code}"
    );
}

#[test]
fn the_range_follows_the_form_at_run_time() {
    let reg = Registry::builtin();
    let files = crate::GeradorMakepad
        .gerar(&form_with_track_bar(None), "app", &reg)
        .expect("generating the makepad form");
    let designer = files
        .iter()
        .find(|f| f.caminho.to_string_lossy().ends_with(crate::SUFIXO_GERADO))
        .expect("makepad designer file");
    let code = &designer.conteudo;
    assert!(
        code.contains("apply_over(cx, live! { min: (self.form."),
        "missing apply_over min in designer code: {code}"
    );
    assert!(
        code.contains("max: (self.form."),
        "missing apply_over max in designer code: {code}"
    );
    let apply_idx = code
        .find("self.ui.slider(id!(track_bar1)).apply_over(cx, live! { min: (self.form.")
        .expect("apply_over for track_bar1");
    let set_idx = code
        .find("self.ui.slider(id!(track_bar1)).set_value(cx, self.form.")
        .expect("set_value for track_bar1");
    assert!(
        apply_idx < set_idx,
        "apply_over ({apply_idx}) must come before set_value ({set_idx})"
    );
}

/// `Knob` is our own slider; the accent goes by the name each slider gives it.
#[test]
fn the_accent_reaches_every_look() {
    let doc = Document::new("form_main", "Form");
    let reg = Registry::builtin();
    let mut node = Node::new("tb_1", "TrackBar");
    node.set_name("tb_1");
    let yellow = crawrad_ir::Color::rgb(0xF2, 0xBC, 0x4A);
    node.props
        .insert("makepad.AccentColor".into(), Value::Color(yellow));
    for (look, widget, says) in [
        ("Minimal", "<SliderMinimal>", " val_color: "),
        ("Box", "<Slider>", " val_color: "),
        ("Round", "<SliderRound>", " val_color_2: "),
        ("Knob", "<CrawradKnobSlider>", " accent: "),
    ] {
        node.props
            .insert("makepad.look".into(), Value::Enum(look.into()));
        let dsl = TrackBarCodegen
            .emit_dsl(&doc, &reg, &node, 0.0, 0.0, 150.0, 16.0)
            .expect("emit_dsl");
        assert!(dsl.contains(widget), "{look}: {dsl}");
        assert!(dsl.contains(says), "{look}: {dsl}");
    }
}

/// A check box and a radio button keep Makepad's own mark until they are told
/// of a colour or of a size.
#[test]
fn a_mark_says_its_colour_and_its_size() {
    use crate::targets::makepad::components::{checkbox, radio_button};
    let mut node = Node::new("n", "CheckBox");
    node.set_name("n");
    let both = |node: &Node| {
        [checkbox::emit_dsl, radio_button::emit_dsl]
            .map(|emit| emit(node, 0.0, 0.0, 100.0, 20.0).expect("emit_dsl"))
    };
    let [check, radio] = both(&node);
    assert!(check.contains("<CheckBox>") && radio.contains("<RadioButton>"));
    assert!(!check.contains("draw_bg") && !radio.contains("draw_bg"));
    node.props.insert(
        "makepad.AccentColor".into(),
        Value::Color(crawrad_ir::Color::rgb(0xF2, 0xBC, 0x4A)),
    );
    node.props.insert("makepad.BoxSize".into(), Value::Int(16));
    node.props.insert("makepad.BoxGap".into(), Value::Int(9));
    let [check, radio] = both(&node);
    assert!(check.contains("<CrawradAccentCheckBox>"), "{check}");
    assert!(radio.contains("<CrawradAccentRadioButton>"), "{radio}");
    for dsl in [check, radio] {
        assert!(dsl.contains("size: 16.0"), "{dsl}");
        assert!(dsl.contains("left: 19.0"), "words at 25: {dsl}");
    }
}

/// Makepad's slider does nothing with a press on its track: the window takes the thumb
/// there before the slider sees the event, and tells the form only of a new position.
#[test]
fn a_press_on_the_track_moves_the_bar() {
    let mut node = Node::new("track_bar1", "TrackBar");
    let line = |node: &Node| TrackBarCodegen.before_widgets(node, "trk_volume");
    let plain = line(&node).expect("a line");
    assert!(plain.contains("slider::press_track(cx, event, &self.ui.slider(id!(trk_volume))"));
    assert!(plain.contains(".max as f64), 0.0);"), "{plain}");
    let look = Value::Enum("Knob".to_string());
    node.props.insert("makepad.look".to_string(), look);
    let knob = line(&node).expect("a line");
    assert!(knob.contains(".max as f64), 8.0);"), "{knob}");
}

/// A form that hears the mouse writes every control from its own values after its
/// handlers: a bar moved before them was back in its place when it saw the press.
#[test]
fn a_press_on_the_track_is_after_what_the_form_does_with_it() {
    let mut doc = form_with_track_bar(None);
    let form = doc.node_mut("form_main").expect("form root");
    for event in ["on_mouse_down", "on_mouse_wheel"] {
        form.events.insert(event.into(), "hear_it".into());
    }
    let bar = doc.node_mut("tb_1").expect("the bar");
    bar.events.insert("on_mouse_down".into(), "press_it".into());
    let files = crate::targets::makepad::GeradorMakepad.gerar(&doc, "my_app", &Registry::builtin());
    let files = files.expect("generated");
    let mut files = files.iter();
    let designer = files.find(|f| f.caminho.ends_with("form_main.designer.rs"));
    let designer = &designer.expect("designer file").conteudo;
    let track = designer.find("slider::press_track(").expect("the bar");
    let widgets = designer
        .find("        self.ui.handle_event(")
        .expect("widgets");
    assert!(track < widgets);
    let between = &designer[track..widgets];
    assert!(!between.contains("sync_ui"), "{between}");
    assert!(designer[..track].contains("self.form.press_it("));
}
