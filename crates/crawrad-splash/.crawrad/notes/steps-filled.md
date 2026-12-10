---
id: steps-filled
kind: doc
target_file: src/lib.rs
line_hint: 191
author: 
created: 
title: "filled"
tags: []
signature: "pub fn filled (& self , expected : usize , shaders : ShaderCount , within : Option < (usize , usize) >) -> f32"
---

Gives how full the bar is, counting the running step's own progress.

# Examples

```rust
use crawrad_splash::{ShaderCount, Steps};
use std::time::Instant;

let mut steps = Steps::default();
steps.begin("Starting the IDE", Instant::now());
steps.begin("Loading the interface", Instant::now());
// One step finished of four expected, and the running one is half way.
assert_eq!(steps.filled(4, ShaderCount::default(), Some((50, 100))), 0.375);
// Saying nothing is the old behaviour: only finished steps count.
assert_eq!(steps.filled(4, ShaderCount::default(), None), 0.25);
```
