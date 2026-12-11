---
id: terminalmodel-active-live-mut
kind: doc
target_file: src/lib.rs
line_hint: 142
author: 
created: 
title: "TerminalModel::active_live_mut"
tags: []
signature: "pub fn active_live_mut (& mut self) -> Option < & mut pty :: LiveTerminal >"
---

The shell of the active tab, when it has one, to be told something.

The sibling of `active_live`, and private: everything that CHANGES a shell is
a method on this model, so the panel cannot reach in and set a field the model
would have compared first.

# Examples

```
let mut model = crawrad_terminal::TerminalModel::default();
// the welcome page has no shell to be told anything
assert!(model.active_live_mut().is_none());
```
