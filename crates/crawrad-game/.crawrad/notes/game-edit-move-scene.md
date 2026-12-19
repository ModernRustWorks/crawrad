---
id: game-edit-move-scene
kind: doc
target_file: src/edit.rs
line_hint: 145
author: 
created: 
title: "move_scene"
tags: []
signature: "pub fn move_scene(flow : & mut Flow , name : & str , x : f64 , y : f64) -> Result < () , String >"
---

Sets scene `name`'s canvas position to `(x.max(0.0), y.max(0.0))`.

# Errors

Returns an error if no scene named `name` exists in `flow`.

# Examples

```rust
use crawrad_game::{Flow, add_scene, move_scene};

let mut flow = Flow { version: 1, start: String::new(), scenes: Vec::new(), transitions: Vec::new() };
add_scene(&mut flow, Some("Title")).unwrap();
move_scene(&mut flow, "Title", 120.0, 80.0).unwrap();
assert_eq!(flow.scenes[0].at, Some((120.0, 80.0)));
```
