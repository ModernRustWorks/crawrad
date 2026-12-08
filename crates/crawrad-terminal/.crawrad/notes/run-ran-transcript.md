---
id: run-ran-transcript
kind: doc
target_file: src/run.rs
line_hint: 44
author: 
created: 
title: "Ran::transcript"
tags: []
signature: "pub fn transcript (& self , command : & str) -> String"
---

What the terminal panel appends after a command (#168).

The command echoed, what the shell wrote, the true status line and a fresh
prompt. The shape is decided here rather than in the shell, so it can be
read in a test instead of on a screen.

# Examples

```rust
use crawrad_terminal::run::Ran;

let ran = Ran { text: "hello\n".into(), code: Some(0) };
let t = ran.transcript("echo hello");
assert!(t.starts_with("echo hello\nhello\n"));
assert!(t.contains("exit code 0"));
```
