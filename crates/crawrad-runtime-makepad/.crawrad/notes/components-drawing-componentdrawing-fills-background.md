---
id: components-drawing-componentdrawing-fills-background
kind: doc
target_file: src/components/drawing.rs
line_hint: 152
author: 
created: 
title: "ComponentDrawing::fills_background"
tags: []
signature: "fn fills_background (& self) -> Option < [f32 ; 4] >"
---

The colour this class fills its own rectangle with, if it fills one.

`None` means it paints no background behind its children, so what is behind IT
shows through -- a `GroupBox` draws a frame and nothing else. The class answers
instead of a list elsewhere, because a container that starts filling must not
have to remember a list it does not own.

# Examples

```ignore
fn fills_background(&self) -> Option<[f32; 4]> {
    Some(MAKEPAD_PANEL)
}
```
