---
id: source-control-group
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "Group"
tags: []
signature: "pub enum Group"
---

The three lists the source control panel shows (#153).

The order is not cosmetic: a conflict blocks the commit, so it is read
first; what is staged is what the next commit will contain; what is only
on disk comes last.

# Examples

```rust
// `Group::ALL` is the order the panel draws.
```
