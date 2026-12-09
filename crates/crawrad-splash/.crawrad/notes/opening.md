---
id: opening
kind: doc
target_file: src/lib.rs
line_hint: 87
author: 
created: 
title: "opening"
tags: []
signature: "pub fn opening () -> usize"
---

What the last `opening_step` said.

Read by the splash on its own thread, which polls rather than waits. An
atomic and not a channel: one number, one writer, one reader.

# Examples

```rust
crawrad_splash::opening_step(2);
assert_eq!(crawrad_splash::opening(), 2);
```
