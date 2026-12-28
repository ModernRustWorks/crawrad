---
id: remember-windowmemory
kind: doc
target_file: src/remember.rs
line_hint: 112
author: 
created: 
title: "WindowMemory"
tags: []
signature: "pub struct WindowMemory"
---

The memory of the main window of a program.

# Examples

```rust
use crawrad_runtime_makepad::remember::WindowMemory;

let memory = WindowMemory::default();
assert!(format!("{memory:?}").starts_with("WindowMemory"));
```
