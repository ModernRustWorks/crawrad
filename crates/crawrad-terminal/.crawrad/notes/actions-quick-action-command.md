---
id: actions-quick-action-command
kind: doc
target_file: src/actions.rs
line_hint: 83
author: 
created: 
title: "quick_action_command"
tags: []
signature: "pub fn quick_action_command (action : & str) -> Option < & 'static str >"
---

The command a quick-action button runs in the terminal's shell.

It used to be `quick_action_output`, which printed a CANNED answer --
"Everything up-to-date", "475 passed" -- without running anything, so
clicking Push said the push had worked and nothing had been sent. The
button now types the real command into the live shell, where its real
output follows (11/12/2026).

# Examples

```rust
use crawrad_terminal::actions::quick_action_command;

assert_eq!(quick_action_command("build"), Some("cargo build"));
// never a printed result: what comes back is a command to run
assert!(!quick_action_command("push").unwrap().contains("up-to-date"));
assert_eq!(quick_action_command("nonsense"), None);
```
