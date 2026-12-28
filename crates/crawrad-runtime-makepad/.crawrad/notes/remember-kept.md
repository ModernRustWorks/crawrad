---
id: remember-kept
kind: doc
target_file: src/remember.rs
line_hint: 27
author: 
created: 
title: "Kept"
tags: []
signature: "pub struct Kept"
---

Where a window was, how big, and whether it was maximized.

# Examples

```rust
use crawrad_runtime_makepad::remember::Kept;

let kept = Kept { at: (100.0, 80.0), size: (800.0, 600.0), maximized: false };
assert!(!kept.maximized);
```
