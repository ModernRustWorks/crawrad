//! A form looks for the pointer in the area a widget answers with. Makepad takes it from
//! the `#[redraw]` pen when no field is marked `#[area]`, and a pen that draws several
//! shapes keeps only the last: a `PaintBox` heard clicks on the last shape painted.

use std::path::Path;

#[test]
fn a_widget_that_keeps_its_area_answers_with_it() {
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut kept = 0;
    let mut silent = Vec::new();
    for entry in std::fs::read_dir(sources).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = source.lines().map(str::trim).collect();
        for (at, line) in lines.iter().enumerate() {
            if *line != "area: Area," {
                continue;
            }
            kept += 1;
            let marked = lines[..at]
                .iter()
                .rev()
                .take_while(|l| l.starts_with("#[") || l.starts_with("//"))
                .any(|l| matches!(*l, "#[area]" | "#[redraw]"));
            if !marked {
                silent.push(format!("{}:{}", path.display(), at + 1));
            }
        }
    }
    assert!(kept >= 11, "only {kept} widgets found, the scan is blind");
    assert!(silent.is_empty(), "mark the field #[area]: {silent:#?}");
}
