---
id: source-control-opened-for
kind: doc
target_file: src/source_control.rs
line_hint: 334
author: 
created: 
title: "SourceControl::opened_for"
tags: []
signature: "pub fn opened_for (& self) -> Option < & Path >"
---

Returns the folder this panel was last opened for.

MCP tools and `view.get_source_control` compare this against the current
project folder so they reopen when the workspace changes and refresh in
place otherwise.

# Examples

```rust
use crawrad_host::source_control::SourceControl;

let sc = SourceControl::default();
assert!(sc.opened_for().is_none());
```
