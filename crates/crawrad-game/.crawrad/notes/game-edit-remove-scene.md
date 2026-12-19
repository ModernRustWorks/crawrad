---
id: game-edit-remove-scene
kind: doc
target_file: src/edit.rs
line_hint: 66
author: 
created: 
title: "remove_scene"
tags: []
signature: "pub fn remove_scene(flow : & mut Flow , name : & str) -> Result < () , String >"
---

Removes scene `name` and every transition touching it.

# Errors

Returns an error if `name` does not exist or is currently the `start` scene.

# Examples

```rust
use crawrad_game::{Flow, add_scene, remove_scene, set_start};

let mut flow = Flow { version: 1, start: String::new(), scenes: Vec::new(), transitions: Vec::new() };
add_scene(&mut flow, Some("Title")).unwrap();
add_scene(&mut flow, Some("Play")).unwrap();
set_start(&mut flow, "Title").unwrap();
remove_scene(&mut flow, "Play").unwrap();
assert_eq!(flow.scenes.len(), 1);
```
