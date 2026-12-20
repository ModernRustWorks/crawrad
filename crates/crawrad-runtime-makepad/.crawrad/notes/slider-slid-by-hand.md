---
id: slider-slid-by-hand
kind: doc
target_file: src/slider.rs
line_hint: 8
author: 
created: 
title: "SlidByHand"
tags: []
signature: "pub trait SlidByHand"
---

A slider's value moved by a drag, never by a number typed into its value box.

A generated TrackBar shows no value, so the number Makepad's slider would
take from its hidden value box is not a change: `slid_by_hand` answers only
`SliderAction::Slide`, where `slided` answers `TextSlide` too.

# Examples

```rust
use crawrad_runtime_makepad::makepad_widgets::*;
use crawrad_runtime_makepad::slider::SlidByHand;

fn moved(slider: &SliderRef, actions: &Actions) -> Option<i64> {
    slider.slid_by_hand(actions).map(|v| v.round() as i64)
}
```
