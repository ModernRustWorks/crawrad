---
id: game-edit-set-start
kind: doc
target_file: src/edit.rs
line_hint: 81
author: 
created: 
title: "set_start"
tags: []
signature: "pub fn set_start(flow : & mut Flow , name : & str) -> Result < () , String >"
---

Sets `flow.start` to `name`.

# Errors

Returns an error if no scene named `name` exists in `flow`.

# Examples

```rust
use crawrad_game::{Flow, add_scene, set_start};

let mut flow = Flow { version: 1, start: String::new(), scenes: Vec::new(), transitions: Vec::new() };
add_scene(&mut flow, Some("Title")).unwrap();
set_start(&mut flow, "Title").unwrap();
assert_eq!(flow.start, "Title");
```
