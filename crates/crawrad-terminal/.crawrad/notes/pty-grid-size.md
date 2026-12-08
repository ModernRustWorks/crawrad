---
id: pty-grid-size
kind: doc
target_file: src/pty.rs
line_hint: 30
author: 
created: 
title: "GridSize"
tags: []
signature: "pub struct GridSize"
---

The size of a terminal's grid, in cells (#168).

The pixel sizes a pty is told are a plausible cell and not a measurement:
nothing here draws, and a program that asks how wide it is needs an answer.

# Examples

```rust
// Driven in src/test/pty/test.rs against a real shell.
```
