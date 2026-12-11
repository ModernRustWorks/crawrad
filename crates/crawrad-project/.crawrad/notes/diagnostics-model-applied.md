---
id: diagnostics-model-applied
kind: doc
target_file: src/diagnostics_model.rs
line_hint: 549
author: 
created: 
title: "applied"
tags: []
signature: "pub fn applied (text : & str , edits : & [Edit]) -> Result < String , String >"
---

**One file's text with the edits made** (#167).

Back to FRONT, because an edit earlier in the file moves every byte after
it: applying them in the order cargo lists them puts the second cut in the
wrong place.

# Errors

A phrase for the panel. The edits overlap, reach past the end of the file,
or fall inside a character -- each of which would corrupt the person's
source, and the last of which would panic. A fix that cannot be made
cleanly is a fix to show, not to run.

# Examples

```rust
use crawrad_project::diagnostics_model::{applied, Edit};
use std::path::PathBuf;

let edit = Edit {
    file: PathBuf::from("src/lib.rs"),
    from: 4,
    to: 9,
    replacement: "goodbye".to_string(),
};
assert_eq!(applied("say hello.", &[edit]).unwrap(), "say goodbye.");
```
