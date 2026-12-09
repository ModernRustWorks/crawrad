---
id: terminalmodel-resize
kind: doc
target_file: src/lib.rs
line_hint: 114
author: 
created: 
title: "TerminalModel::resize"
tags: []
signature: "pub fn resize (& mut self , size : pty :: GridSize) -> bool"
---

Tells the active tab's shell that the panel is a different size.

Answers whether there was a shell to tell. Nothing happens on a tab without
one, and that is not a failure: the Welcome page has no shell whose idea of the
edge could be wrong.

Called on every frame the panel's measurement changes, so it has to be cheap
when nothing changed -- which is why the comparison lives in
`pty::LiveTerminal::resize` and not here.

# Examples

```rust
use crawrad_terminal::{TerminalModel, pty::GridSize};

// The Welcome tab is a page, not a shell, so there is nobody to tell.
assert!(!TerminalModel::new().resize(GridSize::default()));
```
