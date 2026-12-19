---
id: game-edit-remove-transition
kind: doc
target_file: src/edit.rs
line_hint: 127
author: 
created: 
title: "remove_transition"
tags: []
signature: "pub fn remove_transition(flow : & mut Flow , index : usize) -> Result < () , String >"
---

Removes the transition at `index`.

# Errors

Returns an error if `index` is out of range for `flow.transitions`.

# Examples

```rust
use crawrad_game::{Flow, Key, Trigger, add_scene, add_transition, remove_transition};

let mut flow = Flow { version: 1, start: String::new(), scenes: Vec::new(), transitions: Vec::new() };
add_scene(&mut flow, Some("Title")).unwrap();
add_scene(&mut flow, Some("Play")).unwrap();
add_transition(&mut flow, "Title", "Play", Trigger::Key(Key::Space)).unwrap();
remove_transition(&mut flow, 0).unwrap();
assert!(flow.transitions.is_empty());
```
