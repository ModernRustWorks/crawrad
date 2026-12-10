---
id: process-open-in-system
kind: doc
target_file: src/process.rs
line_hint: 200
author: 
created: 
title: "open_in_system"
tags: []
signature: "pub fn open_in_system (target : & std :: path :: Path)"
---

Opens a file in whatever program the system gives it, without a console window.

# Examples

```rust
use crawrad_os::process::open_in_system;
use std::path::Path;

// Fire and forget: it answers nothing, because nothing it could say is
// actionable -- the program that opens is the user's choice, not ours.
let _ = open_in_system as fn(&Path);
```
