---
id: game-ctx
kind: doc
target_file: src/game.rs
line_hint: 120
author: 
created: 
title: "Ctx"
tags: []
signature: "pub struct Ctx"
---

Per-frame timing and input state passed to game handlers.

# Examples

```rust
use crawrad_runtime_makepad::game::{Ctx, Key};

let ctx = Ctx::test_with_key(Key::Space);
assert!(ctx.pressed(Key::Space));
```
