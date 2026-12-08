---
id: workspace-preferences-adopt-scheme
kind: doc
target_file: src/workspace.rs
line_hint: 1228
author: 
created: 
title: "Preferences::adopt_scheme"
tags: []
signature: "pub fn adopt_scheme (& mut self , imported : crate :: color_scheme_file :: ImportedScheme)"
---

Takes on a colour scheme that came from a file (#164).

It lands as `Custom`, because the colours came from somebody else: naming
them after a ready-made scheme would make the drop-down lie about what the
editor is drawing. The scheme they were derived from is kept as the base.

# Examples

```rust
// After this, the drop-down reads `Custom (based on <the file's base>)`.
```
