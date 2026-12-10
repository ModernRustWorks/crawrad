---
id: pty-liveterminal-selected-cells
kind: doc
target_file: src/pty.rs
line_hint: 324
author: 
created: 
title: "LiveTerminal::selected_cells"
tags: []
signature: "pub fn selected_cells (& self) -> Option < alacritty_terminal :: selection :: SelectionRange >"
---

**Which cells are selected**, for whatever draws the highlight.

The range the terminal resolved, with its ends in order however the
person dragged: a selection made right to left comes back left to
right, so a drawer never has to ask which way round it is.

`None` when nothing is selected, and also when the selection the
person started covers no cell at all -- a click with no drag.

# Examples

```rust,no_run
# use crawrad_terminal::pty::{GridSize, LiveTerminal};
# use crawrad_terminal::session::ShellType;
# let term = LiveTerminal::start(ShellType::Cmd, ".", GridSize::default()).unwrap();
assert!(term.selected_cells().is_none());
```
