---
id: source-control-tool-view-json
kind: doc
target_file: src/source_control_tool.rs
line_hint: 69
author: 
created: 
title: "view_json"
tags: []
signature: "pub fn view_json (sc : & SourceControl , rects : & [(usize , [f64 ; 4])]) -> Value"
---

Serializes the Source Control model for `view.get_source_control`.

Reading from `SourceControl` instead of only the drawn widget ensures
`view.get_source_control` returns live rows even before the panel has
been opened or painted, while still attaching `rect` for drawn rows.

# Examples

```rust
use crawrad_host::source_control::SourceControl;
use crawrad_host::source_control_tool::view_json;

let sc = SourceControl::default();
let json = view_json(&sc, &[]);
assert!(json["rows"].is_array());
```
