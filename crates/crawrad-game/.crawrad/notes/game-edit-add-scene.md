---
id: game-edit-add-scene
kind: doc
target_file: src/edit.rs
line_hint: 12
author: 
created: 
title: "add_scene"
tags: []
signature: "pub fn add_scene(flow : & mut Flow , name : Option < & str >) -> Result < String , String >"
---

Appends an empty scene; with no name it picks the first free `SceneN`.

# Errors

Returns an error if `name` is not valid `UpperCamelCase` or already exists in `flow`.

# Examples

```rust
use crawrad_game::{Flow, add_scene};

let mut flow = Flow { version: 1, start: String::new(), scenes: Vec::new(), transitions: Vec::new() };
let name = add_scene(&mut flow, None).unwrap();
assert_eq!(name, "Scene2");
```
