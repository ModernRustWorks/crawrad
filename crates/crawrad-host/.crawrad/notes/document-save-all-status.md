---
id: document-save-all-status
kind: doc
target_file: src/document.rs
line_hint: 400
author: 
created: 
title: "save_all_status"
tags: []
signature: "pub fn save_all_status (saved : usize , with_form : bool , failed : & [String] , form_ok : bool) -> String"
---

What the status bar says after Save All.

How many files were written and whether the form went with them, or every
failure joined in one line.

# Examples

```rust
use crawrad_host::document::save_all_status;

assert_eq!(save_all_status(2, false, &[], true), "Saved 2 file(s)");
assert_eq!(save_all_status(1, true, &[], true), "Saved 1 file(s) and the form");
assert_eq!(save_all_status(0, true, &[], false), "The form could not be saved");
assert_eq!(
    save_all_status(0, false, &["a.rs: denied".into()], true),
    "Save failed: a.rs: denied"
);
```
