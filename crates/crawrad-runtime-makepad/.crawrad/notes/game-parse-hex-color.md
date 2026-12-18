---
id: game-parse-hex-color
kind: doc
target_file: src/game.rs
line_hint: 166
author: 
created: 
title: "parse_hex_color"
tags: []
signature: "pub fn parse_hex_color(hex: &str) -> Vec4"
---

Parses a `#rrggbb` hex string into a Makepad `Vec4`.

# Examples

```rust
use crawrad_runtime_makepad::game::parse_hex_color;
use makepad_widgets::vec4;

assert_eq!(parse_hex_color("#ff0000"), vec4(1.0, 0.0, 0.0, 1.0));
```
