//! A `Chart` in the generated program: over a Dataset, and with the values of the code.

use crate::targets::makepad::GeradorMakepad;
use crate::{AlvoGerador, Gerador};
use crawrad_ir::{Document, Node, Rect, Value};
use crawrad_registry::Registry;

/// A form with `chart1`; `bound` gives it the dataset `dst1`.
fn form(bound: bool) -> Document {
    let mut doc = Document::new("form_main", "Form");
    doc.node_mut("form_main")
        .expect("the root")
        .set_name("form_main");
    let mut connection = Node::new("conn1", "Connection");
    connection.set_name("conn1");
    connection
        .props
        .insert("url".into(), Value::Str("sqlite://shop.db".into()));
    let mut dataset = Node::new("dst1", "Dataset");
    dataset.set_name("dst1");
    dataset
        .props
        .insert("connection".into(), Value::Ref("conn1".into()));
    dataset
        .props
        .insert("table".into(), Value::Str("sales".into()));
    let mut chart = Registry::builtin()
        .instantiate("Chart", "chart1", Rect::new(8.0, 8.0, 400.0, 300.0))
        .expect("in the catalogue");
    chart.set_name("chart1");
    chart
        .events
        .insert("on_point_click".into(), "chart1_point_click".into());
    if bound {
        chart
            .props
            .insert("dataset".into(), Value::Ref("dst1".into()));
        for node in [connection, dataset] {
            doc.add_child("form_main", node).expect("it goes in");
        }
    }
    doc.add_child("form_main", chart).expect("it goes in");
    doc
}

/// The catalogue with the data components of `portadb-crawrad`.
fn catalogue() -> Registry {
    let text = include_str!("../../../../../components/portadb-crawrad/manifest.json");
    let manifest: crawrad_package::manifest::Manifest =
        serde_json::from_str(text).expect("a valid manifest");
    let mut all = Registry::builtin();
    for component in manifest.to_components().expect("it converts") {
        all.register_external(component).expect("it is new");
    }
    all
}

fn designer(doc: &Document) -> String {
    let files = GeradorMakepad
        .gerar(doc, "app", &catalogue())
        .expect("it generates");
    files
        .iter()
        .find(|f| f.caminho.ends_with("form_main.designer.rs"))
        .expect("the designer's file")
        .conteudo
        .clone()
}

#[test]
fn a_chart_over_a_dataset_follows_its_records() {
    let doc = form(true);
    let code = designer(&doc);
    assert!(code.contains("chart1 = <CrawradChart>"));
    assert!(code.contains("use crawrad_binding::ChartFollow;"));
    assert!(code.contains("pub chart1_follow: ChartFollow,"));
    assert!(code.contains("pub dst1_adapter: Option<DatasetAdapter>,"));
    assert!(code.contains("self.chart1_follow.records(adapter"));
    assert!(code.contains("self.form.chart1_point_click(spot.series, spot.index);"));
    let crates = crate::dependencies::component_dependencies(&doc, AlvoGerador::Makepad);
    assert!(crates.iter().any(|d| d.nome() == "crawrad-binding"));
}

#[test]
fn a_chart_with_no_dataset_draws_what_the_code_gives_it() {
    let code = designer(&form(false));
    assert!(code.contains("&self.form.chart1.data"));
    assert!(!code.contains("ChartFollow"));
    assert!(!code.contains("DatasetAdapter"));
}
