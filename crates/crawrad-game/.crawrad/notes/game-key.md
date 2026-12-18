---
id: game-key
kind: doc
target_file: src/flow.rs
line_hint: 150
author: 
created: 
title: "Key"
tags: []
signature: "pub enum Key"
---

Closed set of keys supported by `.crawflow` games.

# Examples

```rust
use crawrad_game::Key;

assert_ne!(Key::Space, Key::Enter);
```
