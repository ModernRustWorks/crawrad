---
id: game-touch-stick-keys
kind: doc
target_file: src/game.rs
line_hint: 233
author: 
created: 
title: "touch_stick_keys"
tags: []
signature: "pub fn touch_stick_keys (offset : DVec2 , left_half : bool) -> [Option < Key > ; 2]"
---

Maps a drag offset to `[horizontal, vertical]` stick keys.

`W/A/S/D` on the left half of the view, the arrows on the right half.
The offset is measured from where the finger went down.

# Examples

```rust
use crawrad_runtime_makepad::game::{Key, touch_stick_keys};
use makepad_widgets::dvec2;

assert_eq!(
    touch_stick_keys(dvec2(-20.0, -20.0), true),
    [Some(Key::A), Some(Key::W)]
);
```
