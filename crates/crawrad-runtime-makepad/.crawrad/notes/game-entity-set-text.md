---
id: game-entity-set-text
kind: doc
target_file: src/game.rs
line_hint: 139
author: 
created: 
title: "Entity::set_text"
tags: []
signature: "pub fn set_text(&mut self, to: impl Into<String>)"
---

Writes `to` in an entity that is a text; any other stays as it is.

# Examples

```rust
use crawrad_runtime_makepad::game::*;

let mut score = Entity::rect(0.0, 0.0, 200.0, 40.0, parse_hex_color("#ffffff"));
score.look = Look::Text { text: "COINS 0".into(), size: 32.0, color: parse_hex_color("#ffffff") };
score.set_text("COINS 1");
assert!(matches!(score.look, Look::Text { text, .. } if text == "COINS 1"));
```
