---
id: remember-place
kind: doc
target_file: src/remember.rs
line_hint: 74
author: 
created: 
title: "place"
tags: []
signature: "pub fn place(app: &str) -> Option<PathBuf>"
---

Where a program keeps its window: `window.txt` in its folder of the person.

Nowhere in a browser or on a phone, where the window is the system's.

# Examples

```rust
use crawrad_runtime_makepad::remember::place;

if let Some(file) = place("my_app") {
    assert!(file.ends_with("my_app/window.txt"));
}
```
