---
id: color-scheme-file-import-dialog
kind: doc
target_file: src/color_scheme_file.rs
line_hint: 190
author: 
created: 
title: "import_dialog"
tags: []
signature: "pub fn import_dialog () -> Option < Result < ImportedScheme , String > >"
---

Asks for a file and reads an editor colour scheme from it (#164).

The dialog lives here and not in the shell: the shell's share of this is a
button, and `crawrad_runtime::file_dialog` answers
`CRAWRAD_FILE_DIALOG_ANSWER`, so the whole trip is provable without a
window. `None` means the person cancelled, which is not a failure.

# Examples

```rust
// Driven in tests through CRAWRAD_FILE_DIALOG_ANSWER.
```
