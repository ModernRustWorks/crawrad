---
id: game-edit-set-trigger
kind: doc
target_file: src/edit.rs
line_hint: 118
author: 
created: 
title: "set_trigger"
tags: []
signature: "pub fn set_trigger(flow : & mut Flow , index : usize , trigger : Trigger) -> Result < () , String >"
---

Replaces the trigger of the transition at `index`.

# Errors

Returns an error if `index` is out of range, the timer is non-positive, or another transition shares the same route and trigger.

# Examples

```rust
use crawrad_game::{Flow, Key, Trigger, add_scene, add_transition, set_trigger};

let mut flow = Flow { version: 1, start: String::new(), scenes: Vec::new(), transitions: Vec::new() };
add_scene(&mut flow, Some("Title")).unwrap();
add_scene(&mut flow, Some("Play")).unwrap();
add_transition(&mut flow, "Title", "Play", Trigger::Key(Key::Space)).unwrap();
set_trigger(&mut flow, 0, Trigger::Timer(2.0)).unwrap();
assert_eq!(flow.transitions[0].trigger, Trigger::Timer(2.0));
```
