---
id: pty-live-terminal-start
kind: doc
target_file: src/pty.rs
line_hint: 88
author: 
created: 
title: "LiveTerminal::start"
tags: []
signature: "pub fn start (shell : ShellType , cwd : & str , size : GridSize) -> Result < Self , String >"
---

Starts a shell inside a pseudo-terminal (#168).

# Errors

A phrase for the panel: the shell could not be started.

# Examples

```rust
// Driven in src/test/pty/test.rs against a real shell.
```
