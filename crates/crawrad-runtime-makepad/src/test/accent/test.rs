/// A `View` takes the pointer only when it has a cursor: without one the click goes to
/// the control beneath, that looks off and answers.
#[test]
fn what_fades_a_control_stops_its_clicks() {
    let source = include_str!("../../accent.rs");
    let from = source.find("CrawradDimLayer = <View>").expect("the layer");
    let layer = &source[from..];
    let layer = &layer[..layer.find("fn pixel").expect("its picture")];
    for line in ["visible: false", "cursor: Arrow", "show_bg: true"] {
        assert!(layer.contains(line), "{line}");
    }
}
