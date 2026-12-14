---
id: steps-running-line
kind: doc
target_file: src/lib.rs
line_hint: 159
author: 
created: 
title: "running_line"
tags: []
signature: "pub fn running_line (& self , shaders : ShaderCount) -> String"
---

Gives the running step's label, with the shader counter while they compile.

What the step is working on is drawn on a line of its own under this one, so a long name never runs under the counter at the right of the row.

# Examples

```rust
use crawrad_splash::{ShaderCount, Steps};
use std::time::Instant;

let mut steps = Steps::default();
steps.begin("Loading the interface", Instant::now());
assert_eq!(steps.running_line(ShaderCount::default()), "Loading the interface");
```
