//! Makepad expands the documents in the order they are registered. One that uses another
//! registered later, or two that use each other, close the program before its window.

use std::path::Path;

#[test]
fn every_document_is_registered_after_the_ones_it_uses() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let read = |name: &str| std::fs::read_to_string(src.join(name)).unwrap();
    let lib = read("lib.rs");
    let order: Vec<&str> = lib
        .lines()
        .filter_map(|l| l.trim().strip_prefix("crate::"))
        .filter_map(|l| l.strip_suffix("::live_design(cx);"))
        .collect();
    assert!(order.len() > 40, "found only {}", order.len());
    let place = |module: &str| order.iter().position(|m| *m == module);
    let mut wrong = Vec::new();
    for (at, module) in order.iter().enumerate() {
        let text = read(&format!("{module}.rs"));
        let Some((_, design)) = text.split_once("live_design! {") else {
            continue;
        };
        for line in design.lines().take_while(|l| !l.starts_with('}')) {
            let used = line.trim().strip_prefix("use crate::");
            let used = used.and_then(|l| l.split("::").next());
            if let Some(used) = used
                && place(used).is_none_or(|p| p >= at)
            {
                wrong.push(format!("{module} uses {used}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
