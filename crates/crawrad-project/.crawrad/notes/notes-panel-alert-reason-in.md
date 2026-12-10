---
id: notes-panel-alert-reason-in
kind: doc
target_file: src/notes_panel.rs
line_hint: 501
author: 
created: 
title: "alert_reason_in"
tags: []
signature: "pub fn alert_reason_in (note : & SidecarNote , source : Option < & str > , line : Option < usize > , scanned : Option < & DocTargets < '_ > >) -> Option < String >"
---

Gives the same alert as `alert_reason`, from a file that was already scanned.

# Examples

```rust
use crawrad_project::doc_note::DocTargets;
use crawrad_project::notes_panel::alert_reason_in;
use crawrad_project::sidecar_notes::{NoteKind, SidecarNote};

let note = SidecarNote {
    kind: NoteKind::Comment,
    ..SidecarNote::default()
};
let scanned = DocTargets::of("pub fn hello() {}");
assert_eq!(alert_reason_in(&note, Some("pub fn hello() {}"), Some(1), Some(&scanned)), None);
```
