---
id: remember-kept-write
kind: doc
target_file: src/remember.rs
line_hint: 39
author: 
created: 
title: "Kept::write"
tags: []
signature: "pub fn write(&self) -> String"
---

The text of the file.

# Examples

```rust
use crawrad_runtime_makepad::remember::Kept;

let kept = Kept { at: (100.0, 80.0), size: (800.0, 600.0), maximized: true };
assert!(kept.write().ends_with("maximized true\n"));
```
