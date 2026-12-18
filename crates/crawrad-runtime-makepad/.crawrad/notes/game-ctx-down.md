---
id: game-ctx-down
kind: doc
target_file: src/game.rs
line_hint: 139
author: 
created: 
title: "Ctx::down"
tags: []
signature: "pub fn down(&self, key: Key) -> bool"
---

Returns true while `key` is held down.

# Examples

```rust
use crawrad_runtime_makepad::game::{Ctx, Key};

let ctx = Ctx::test_with_key(Key::W);
assert!(ctx.down(Key::W));
```
