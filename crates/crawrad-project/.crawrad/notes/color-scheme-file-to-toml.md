---
id: color-scheme-file-to-toml
kind: doc
target_file: src/color_scheme_file.rs
line_hint: 56
author: 
created: 
title: "to_toml"
tags: []
signature: "pub fn to_toml (name : & str , base : EditorColorScheme , syntax : & EditorCustomColors , diagnostic : & EditorDiagnosticColors) -> String"
---

Writes an editor colour scheme out as TOML, ready to be sent to somebody
(#164).

TOML because a person opens it, reads it and fixes a hex by hand: a scheme
is not a binary and should not pretend to be one. The comment at the top is
part of the format, so a file that lands in a chat window says what it is.

# Examples

```rust
use crawrad_project::color_scheme_file::to_toml;
use crawrad_project::workspace::{
    EditorColorScheme, EditorCustomColors, EditorDiagnosticColors,
};

let text = to_toml(
    "Mine",
    EditorColorScheme::ModernDark,
    &EditorCustomColors::default(),
    &EditorDiagnosticColors::default(),
);
assert!(text.contains("name = \"Mine\""));
```
