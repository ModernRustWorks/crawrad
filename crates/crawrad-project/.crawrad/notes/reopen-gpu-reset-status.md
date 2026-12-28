---
id: reopen-gpu-reset-status
kind: doc
target_file: src/reopen.rs
line_hint: 12
author: 
created: 
title: "GPU_RESET_STATUS"
tags: []
signature: "pub const GPU_RESET_STATUS : & str = \"The graphics driver restarted; CrawRAD reopened. Unsaved files are offered below.\""
---

Status bar message shown once after reopening from a GPU reset.

Displayed when the IDE starts with [`GPU_RESET_FLAG`](crate::reopen::GPU_RESET_FLAG)
so the user knows why the window reopened and where to recover unsaved buffers.

# Examples

```rust
use crawrad_project::reopen::GPU_RESET_STATUS;

assert!(GPU_RESET_STATUS.contains("graphics driver restarted"));
```
