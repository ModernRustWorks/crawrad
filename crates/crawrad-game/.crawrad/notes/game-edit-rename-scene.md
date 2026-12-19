---
id: game-edit-rename-scene
kind: doc
target_file: src/edit.rs
line_hint: 39
author: 
created: 
title: "rename_scene"
tags: []
signature: "pub fn rename_scene(flow : & mut Flow , old : & str , new : & str) -> Result < () , String >"
---

Renames scene `old` to `new`, updating `start` and all transitions.

# Errors

Returns an error if `old` does not exist, `new` is not `UpperCamelCase`, or `new` is already taken.

# Examples

```rust
use crawrad_game::{Flow, add_scene, rename_scene};

let mut flow = Flow { version: 1, start: String::new(), scenes: Vec::new(), transitions: Vec::new() };
add_scene(&mut flow, Some("Title")).unwrap();
rename_scene(&mut flow, "Title", "Intro").unwrap();
assert_eq!(flow.scenes[0].name, "Intro");
```
