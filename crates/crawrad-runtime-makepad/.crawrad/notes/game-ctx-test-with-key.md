---
id: game-ctx-test-with-key
kind: doc
target_file: src/game.rs
line_hint: 157
author: 
created: 
title: "Ctx::test_with_key"
tags: []
signature: "pub fn test_with_key(key: Key) -> Self"
---

Creates a deterministic `Ctx` with `key` pressed and down.

# Examples

```rust
use crawrad_runtime_makepad::game::{Ctx, Key};

let ctx = Ctx::test_with_key(Key::Space);
assert!(ctx.pressed(Key::Space));
```
