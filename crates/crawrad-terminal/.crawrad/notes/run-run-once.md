---
id: run-run-once
kind: doc
target_file: src/run.rs
line_hint: 70
author: 
created: 
title: "run_once"
tags: []
signature: "pub fn run_once (shell : ShellType , cwd : & str , command : & str) -> Ran"
---

Runs one command in a shell, in a working directory, and waits (#168).

The working directory is honoured because a terminal that ignores it is a
terminal that runs the wrong build. An interactive terminal -- a pty, a
prompt that stays alive between commands -- is the next step and is not
what this is.

# Examples

```rust
// Proved in `src/test/run/test.rs` against the real shell of the machine.
```
