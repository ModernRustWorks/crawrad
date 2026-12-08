---
id: terminalmodel-open-live-shell
kind: doc
target_file: src/lib.rs
line_hint: 66
author: 
created: 
title: "TerminalModel::open_live_shell"
tags: []
signature: "pub fn open_live_shell (& mut self , shell : ShellType , cwd : & str) -> usize"
---

Opens a tab with a shell RUNNING in it (#168).

The tab appears either way: a shell that refuses to start says so on its
own screen, where the person is looking, instead of leaving a tab that
does nothing and explains nothing.

# Examples

```rust
// Driven in src/test/pty/test.rs against a real shell.
```
