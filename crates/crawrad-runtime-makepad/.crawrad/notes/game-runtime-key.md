---
id: game-runtime-key
kind: doc
target_file: src/game.rs
line_hint: 87
author: 
created: 
title: "Key"
tags: []
signature: "pub enum Key"
---

Closed set of input keys tracked by `GameView`.

# Examples

```rust
use crawrad_runtime_makepad::game::Key;

assert_ne!(Key::Space, Key::Enter);
```
