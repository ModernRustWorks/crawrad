---
id: anchors-on-screen
kind: doc
target_file: src/anchors.rs
line_hint: 30
author: 
created: 
title: "on_screen"
tags: []
signature: "pub fn on_screen (geom : & WindowGeom) -> DVec2"
---

Returns the on-screen portion of a window's logical `inner_size`.

On Windows, a maximized window overhangs every edge of the monitor by its
frame (reported in physical pixels via `position`), which Makepad includes in
`inner_size`; this trims that off-screen overhang so anchored controls do not
overshoot.

# Examples

```rust
use makepad_widgets::{dvec2, event::WindowGeom};
use crawrad_runtime_makepad::anchors::on_screen;

let geom = WindowGeom {
    dpi_factor: 1.0,
    can_fullscreen: false,
    xr_is_presenting: false,
    is_fullscreen: false,
    is_topmost: false,
    position: dvec2(100.0, 50.0),
    inner_size: dvec2(800.0, 600.0),
    outer_size: dvec2(816.0, 639.0),
};
assert_eq!(on_screen(&geom), dvec2(800.0, 600.0));
```
