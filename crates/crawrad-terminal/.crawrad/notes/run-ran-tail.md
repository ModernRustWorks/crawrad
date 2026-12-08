---
id: run-ran-tail
kind: doc
target_file: src/run.rs
line_hint: 34
author: 
created: 
title: "Ran::tail"
tags: []
signature: "pub fn tail (& self) -> String"
---

The line a terminal prints after a command, with the TRUE status (#168).

Before this, the panel printed `exit code 0` for work it had never run.
A shell that could not be started says so, which is a different thing from
a command that failed.

# Examples

```rust
use crawrad_terminal::run::Ran;

let ok = Ran { text: String::new(), code: Some(0) };
assert_eq!(ok.tail(), "[Process completed with exit code 0]");
let dead = Ran { text: String::new(), code: None };
assert!(dead.tail().contains("could not be started"));
```
