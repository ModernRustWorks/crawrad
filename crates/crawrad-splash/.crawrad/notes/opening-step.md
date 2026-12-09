---
id: opening-step
kind: doc
target_file: src/lib.rs
line_hint: 81
author: 
created: 
title: "opening_step"
tags: []
signature: "pub fn opening_step (step : usize)"
---

Says which opening step has begun, by its index in `PHASES`.

The splash used to report the SHADERS and nothing else, and the shaders only
start once Makepad does. Before that the IDE reads its component catalogue
and builds its palette, and on the owner's machine that was most of a minute
with the bar frozen at zero.

**A progress bar that cannot move is worse than none**: it states that
something is being measured and then contradicts itself. He read it as a
hang and so did I -- I killed the process three times before thinking to
time it (#221).

# Examples

```rust
// Before reading the component catalogue:
crawrad_splash::opening_step(1);
assert_eq!(crawrad_splash::opening(), 1);
```
