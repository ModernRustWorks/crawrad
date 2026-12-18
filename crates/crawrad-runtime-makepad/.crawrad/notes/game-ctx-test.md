---
id: game-ctx-test
kind: doc
target_file: src/game.rs
line_hint: 145
author: 
created: 
title: "Ctx::test"
tags: []
signature: "pub fn test() -> Self"
---

Creates a deterministic 60 FPS `Ctx` with no keys pressed.

# Examples

```rust
use crawrad_runtime_makepad::game::{Ctx, Key};

let ctx = Ctx::test();
assert!(!ctx.pressed(Key::Space));
```
