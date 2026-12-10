---
id: pty-liveterminal-clear-select
kind: doc
target_file: src/pty.rs
line_hint: 287
author: 
created: 
title: "LiveTerminal::clear_select"
tags: []
signature: "pub fn clear_select (& mut self)"
---

Forgets the **selection**.

# Examples

```rust,no_run
# use crawrad_terminal::pty::{GridSize, LiveTerminal};
# use crawrad_terminal::session::ShellType;
# let mut term = LiveTerminal::start(ShellType::Cmd, ".", GridSize::default()).unwrap();
term.clear_select();
assert!(term.selected().is_none());
```
