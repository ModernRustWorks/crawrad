---
id: color-scheme-file-write-to
kind: doc
target_file: src/color_scheme_file.rs
line_hint: 200
author: 
created: 
title: "write_to"
tags: []
signature: "pub fn write_to (path : & std :: path :: Path , pref : & crate :: workspace :: Preferences) -> String"
---

Writes the editor's colours to a chosen path (#164).

Gives back the phrase for the status bar, success or failure.

Split from the dialog so the half that touches the disk can be proved:
driving the picker from a test would need an environment variable and an
`unsafe` block, and this house allows neither.

# Examples

```rust
// The phrase goes straight to the status bar, success or failure.
```
