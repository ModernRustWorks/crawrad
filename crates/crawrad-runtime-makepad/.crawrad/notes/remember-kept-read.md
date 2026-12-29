---
id: remember-kept-read
kind: doc
target_file: src/remember.rs
line_hint: 48
author: 
created: 
title: "read"
tags: []
signature: "pub fn read(text: &str) -> Option<Self>"
---

What a file says, or nothing when it is not one of ours, or is broken.

# Examples

```rust
use crawrad_runtime_makepad::remember::Kept;

let kept = Kept { at: (100.0, 80.0), size: (800.0, 600.0), maximized: true };
assert_eq!(Kept::read(&kept.write()), Some(kept));
assert_eq!(Kept::read("something else"), None);
```
