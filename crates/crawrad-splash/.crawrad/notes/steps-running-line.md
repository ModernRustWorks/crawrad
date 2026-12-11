---
id: steps-running-line
kind: doc
target_file: src/lib.rs
line_hint: 159
author: 
created: 
title: "running_line"
tags: []
signature: "pub fn running_line (& self , shaders : ShaderCount , doing : Option < & str >) -> String"
---

Gives the running step's line, with what it is working on when it says.

# Examples

```rust
use crawrad_splash::{ShaderCount, Steps};
use std::time::Instant;

let mut steps = Steps::default();
steps.begin("Loading the interface", Instant::now());
// A step that says nothing shows its plain label.
assert_eq!(steps.running_line(ShaderCount::default(), None), "Loading the interface");
// One that does shows the thing, because a name reads as work.
assert_eq!(
    steps.running_line(ShaderCount::default(), Some("notes_panel.rs")),
    "Loading the interface  notes_panel.rs",
);
```
