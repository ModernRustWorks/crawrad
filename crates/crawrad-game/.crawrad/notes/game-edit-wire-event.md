---
id: game-edit-wire-event
kind: doc
target_file: src/edit.rs
line_hint: 192
author: 
created: 
title: "wire_event"
tags: []
signature: "pub fn wire_event(flow : & mut Flow , scene : & str , event : & str) -> Result < String , String >"
---

Names the handler of a scene's `OnEnter`, `OnUpdate` or `OnExit` and returns it.

# Errors

Returns an error if `scene` does not exist or `event` is not `OnEnter`, `OnUpdate`, or `OnExit`.

# Examples

```rust
use crawrad_game::{Flow, add_scene, wire_event};

let mut flow = Flow { version: 1, start: String::new(), scenes: Vec::new(), transitions: Vec::new() };
add_scene(&mut flow, Some("Title")).unwrap();
assert_eq!(wire_event(&mut flow, "Title", "OnEnter").unwrap(), "title_on_enter");
```
