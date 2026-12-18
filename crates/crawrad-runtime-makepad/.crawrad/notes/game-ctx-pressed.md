---
id: game-ctx-pressed
kind: doc
target_file: src/game.rs
line_hint: 133
author: 
created: 
title: "Ctx::pressed"
tags: []
signature: "pub fn pressed(&self, key: Key) -> bool"
---

Returns true on the frame `key` was pressed.

# Examples

```rust
use crawrad_runtime_makepad::game::{Ctx, Key};

let ctx = Ctx::test_with_key(Key::Enter);
assert!(ctx.pressed(Key::Enter));
```
