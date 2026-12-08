---
id: run-one-shot-args
kind: doc
target_file: src/run.rs
line_hint: 48
author: 
created: 
title: "one_shot_args"
tags: []
signature: "pub fn one_shot_args (shell : ShellType , command : & str) -> Vec < String >"
---

The arguments that make a shell run one command and exit (#168).

Each shell has its own, and getting it wrong is silent: `cmd /c` given
pwsh's flag would run nothing and exit zero.

# Examples

```rust
use crawrad_terminal::run::one_shot_args;
use crawrad_terminal::ShellType;

// The flag differs per platform: this variant is `cmd` on Windows and the
// system shell everywhere else.
let args = one_shot_args(ShellType::Cmd, "dir");
assert_eq!(args.last().map(String::as_str), Some("dir"));
```
