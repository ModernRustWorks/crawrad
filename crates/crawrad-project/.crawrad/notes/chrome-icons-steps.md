---
id: chrome-icons-steps
kind: doc
target_file: src/chrome_icons.rs
line_hint: 47
author: 
created: 
title: "steps"
tags: []
signature: "pub fn steps (self) -> & 'static [IconStep]"
---

The drawing of a chrome role (#181). Every role has one.

Icons are drawings of ours and an icon font lives nowhere. This began as an
`Option` with a ratchet counting the roles still answered by a glyph; at zero
the ratchet retired, because a total function makes a role nobody draws a
COMPILE error. The vocabulary is the one the class icons already use: a 16x16
grid, one ink, stroke `crawrad_ir::icon::STROKE`, nothing touching the edge,
and every fill convex and wound forward -- a concave fill paints a speck here,
in silence.

# Examples

```rust
use crawrad_project::icons::Chrome;

// Every role draws, and every drawing is a valid icon.
for role in Chrome::ALL {
    crawrad_ir::icon::validate(role.steps()).expect("a chrome drawing validates");
}
```
