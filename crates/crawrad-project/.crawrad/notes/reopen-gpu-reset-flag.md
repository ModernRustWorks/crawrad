---
id: reopen-gpu-reset-flag
kind: doc
target_file: src/reopen.rs
line_hint: 8
author: 
created: 
title: "GPU_RESET_FLAG"
tags: []
signature: "pub const GPU_RESET_FLAG : & str = \"--reopened-after=gpu-reset\""
---

CLI flag passed when the IDE reopens after a GPU device loss.

Used by [`reopen_args`](crate::reopen::reopen_args) and checked on
startup so the reopened window can display [`GPU_RESET_STATUS`](crate::reopen::GPU_RESET_STATUS).

# Examples

```rust
use crawrad_project::reopen::GPU_RESET_FLAG;

assert_eq!(GPU_RESET_FLAG, "--reopened-after=gpu-reset");
```
