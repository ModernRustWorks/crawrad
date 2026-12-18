---
id: game-key-from-makepad
kind: doc
target_file: src/game.rs
line_hint: 205
author: 
created: 
title: "key_from_makepad"
tags: []
signature: "pub fn key_from_makepad(code: KeyCode) -> Option<Key>"
---

Maps a Makepad `KeyCode` to a game `Key`, if supported.

# Examples

```rust
use crawrad_runtime_makepad::game::{Key, key_from_makepad};
use makepad_widgets::KeyCode;

assert_eq!(key_from_makepad(KeyCode::Space), Some(Key::Space));
```
