---
id: folders-debugger-dir
kind: doc
target_file: src/folders.rs
line_hint: 1
author: 
created: 
title: "debugger_dir"
tags: []
signature: "pub fn debugger_dir () -> PathBuf"
---

Where Check Environment installs the debugger, and the IDE finds it.

One function for the two, so that what is installed is what is looked for.

# Examples

```rust
use crawrad_os::folders::{debugger_dir, tools_dir};

assert_eq!(debugger_dir(), tools_dir().join("lldb"));
```
