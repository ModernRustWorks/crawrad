---
id: reopen-args
kind: doc
target_file: src/reopen.rs
line_hint: 17
author: 
created: 
title: "reopen_args"
tags: []
signature: "pub fn reopen_args (current_args : & [String] , project : Option < & Path >) -> Vec < String >"
---

Builds the argument list for reopening the IDE after a GPU reset.

Drops `argv[0]` and any earlier `--reopened-after` flag, preserves any
positional project path (or inserts `project` when none is present), and
appends `--reopened-after=gpu-reset` so the restarted IDE restores the
same workspace and informs the user.

# Examples

```rust
use std::path::Path;
use crawrad_project::reopen::reopen_args;

let args = vec!["crawrad-ide".to_string()];
assert_eq!(
    reopen_args(&args, Some(Path::new("my_app"))),
    vec!["my_app", "--reopened-after=gpu-reset"]
);
```
