---
id: game-ctx-with-key
kind: doc
target_file: src/game.rs
line_hint: 157
author: 
created: 
title: "Ctx::with_key"
tags: []
signature: "pub fn with_key(mut self, key: Key) -> Self"
---

Holds one more key in this frame, for tests that use several.

The key is both pressed and down, as in [`Ctx::test_with_key`].

# Examples

```rust
use crawrad_runtime_makepad::game::{Ctx, Key};

let ctx = Ctx::test().with_key(Key::Up).with_key(Key::Left);
assert!(ctx.down(Key::Up) && ctx.down(Key::Left));
assert!(!ctx.down(Key::Right));
```
