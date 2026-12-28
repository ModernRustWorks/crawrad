---
id: game-event-unwire
kind: doc
target_file: src/event.rs
line_hint: 93
author: 
created: 
title: "unwire_event"
tags: []
signature: "pub fn unwire_event(flow: &mut Flow, scene: &str, event: &str) -> Result<(), String>"
---

Takes the handler off an event of a scene; its function stays in the code.

# Errors
Returns an error if the scene does not exist or has no such event.

# Examples

```rust
use crawrad_game::{Flow, add_scene, unwire_event, wire_event};

let mut flow = Flow { version: 1, start: String::new(), scenes: Vec::new(), transitions: Vec::new() };
add_scene(&mut flow, Some("Title")).unwrap();
wire_event(&mut flow, "Title", "Key Left").unwrap();
unwire_event(&mut flow, "Title", "OnKey Left").unwrap();
assert!(unwire_event(&mut flow, "Title", "OnKey Left").is_err());
```
