---
id: game-key-handler
kind: doc
target_file: src/flow.rs
line_hint: 107
author: 
created: 
title: "KeyHandler"
tags: []
signature: "pub struct KeyHandler"
---

Binds a key press in a scene to a handler function.

# Examples

```rust
use crawrad_game::{Key, KeyHandler};

let kh = KeyHandler { key: Key::Space, handler: "jump".to_string() };
assert_eq!(kh.key, Key::Space);
```
