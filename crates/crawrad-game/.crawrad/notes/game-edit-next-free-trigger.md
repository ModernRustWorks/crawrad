---
id: game-edit-next-free-trigger
kind: doc
target_file: src/edit.rs
line_hint: 168
author: 
created: 
title: "next_free_trigger"
tags: []
signature: "pub fn next_free_trigger(flow : & Flow , from : & str , to : & str) -> Trigger"
---

Picks the first unused trigger between `from` and `to`.

# Examples

```rust
use crawrad_game::{Flow, Key, Trigger, add_scene, next_free_trigger};

let mut flow = Flow { version: 1, start: String::new(), scenes: Vec::new(), transitions: Vec::new() };
add_scene(&mut flow, Some("Title")).unwrap();
add_scene(&mut flow, Some("Play")).unwrap();
assert_eq!(next_free_trigger(&flow, "Title", "Play"), Trigger::Key(Key::Space));
```
