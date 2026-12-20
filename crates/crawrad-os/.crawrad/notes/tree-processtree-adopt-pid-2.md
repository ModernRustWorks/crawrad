---
id: tree-processtree-adopt-pid-2
kind: doc
target_file: src/tree.rs
line_hint: 80
author: 
created: 
title: "ProcessTree::adopt_pid"
tags: []
signature: "pub fn adopt_pid (pid : u32) -> std :: io :: Result < Self >"
---

Puts the process `pid`, started by someone else, into a new process tree.

For a process this program did not spawn itself, such as the shell a
pseudoconsole starts: dropping the tree ends it.

# Examples

```rust
use crawrad_os::process::no_console;
use crawrad_os::tree::ProcessTree;

let child = no_console("cargo").arg("--version").spawn().unwrap();
let tree = ProcessTree::adopt_pid(child.id());
assert!(tree.is_ok());
```

# Errors

Returns an error if the process cannot be opened, or creating or
assigning the job object fails.
