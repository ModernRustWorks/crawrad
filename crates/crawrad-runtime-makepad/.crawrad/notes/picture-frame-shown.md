---
id: picture-frame-shown
kind: doc
target_file: src/picture.rs
line_hint: 23
author: 
created: 
title: "FrameShown"
tags: []
signature: "pub struct FrameShown"
---

Tracks the last live pixel frame version, texture, and size for an `Image`.

# Examples

```rust
use crawrad_runtime_makepad::picture::FrameShown;

let shown = FrameShown::default();
let _ = shown;
```
