---
id: chrome-icons-steps
kind: doc
target_file: src/chrome_icons.rs
line_hint: 47
author: 
created: 
title: "steps"
tags: []
signature: "pub fn steps (self) -> Option < & 'static [IconStep] >"
---

The drawing of a chrome role, or None while it is still a font glyph (#181).

Icons are drawings of ours and an icon font lives nowhere, so every role moves
here one by one. The `None` arm is the debt that `test/chrome_icons` counts,
and that count only ever goes down; at zero, `codicon.ttf` leaves the
repository. The vocabulary is the one the class icons already use: a 16x16
grid, one ink, stroke `crawrad_ir::icon::STROKE`, nothing touching the edge.

# Examples

```rust
use crawrad_project::icons::Chrome;

// A role that has been drawn answers with its steps.
assert!(Chrome::Close.steps().is_some());
// Every drawing is a valid icon.
for role in Chrome::ALL {
    if let Some(steps) = role.steps() {
        crawrad_ir::icon::validate(steps).expect("a chrome drawing validates");
    }
}
```
