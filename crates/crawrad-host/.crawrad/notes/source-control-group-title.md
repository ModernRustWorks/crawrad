---
id: source-control-group-title
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "Group::title"
tags: []
signature: "pub fn title (self) -> & 'static str"
---

The heading the panel writes above one list.

Upper case, like every other panel heading in the IDE.

# Examples

```rust
assert_eq!(crawrad_host::source_control::Group::Staged.title(), "STAGED CHANGES");
```
