---
id: game-edit-add-transition
kind: doc
target_file: src/edit.rs
line_hint: 91
author: 
created: 
title: "add_transition"
tags: []
signature: "pub fn add_transition(flow : & mut Flow , from : & str , to : & str , trigger : Trigger) -> Result < usize , String >"
---

Appends a transition between `from` and `to` and returns its new index.

# Errors

Returns an error if either scene is missing, the timer is non-positive, or the exact transition already exists.

# Examples

```rust
use crawrad_game::{Flow, Key, Trigger, add_scene, add_transition};

let mut flow = Flow { version: 1, start: String::new(), scenes: Vec::new(), transitions: Vec::new() };
add_scene(&mut flow, Some("Title")).unwrap();
add_scene(&mut flow, Some("Play")).unwrap();
let idx = add_transition(&mut flow, "Title", "Play", Trigger::Key(Key::Space)).unwrap();
assert_eq!(idx, 0);
```
