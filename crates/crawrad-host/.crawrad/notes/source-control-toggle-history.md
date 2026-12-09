---
id: source-control-toggle-history
kind: doc
target_file: src/source_control.rs
line_hint: 752
author: 
created: 
title: "SourceControl::toggle_history"
tags: []
signature: "pub fn toggle_history (& mut self) -> Result < () , String >"
---

Opens the history, or closes it when it is already open.

It lives here and not in the shell because it is a decision about the model's
own state, and because opening it READS GIT -- which is the half that can
refuse, and the half the shell has no business sequencing.

# Errors

Whatever `open_history` refuses with. Closing cannot fail.

# Examples

```rust
use crawrad_host::source_control::SourceControl;

let mut panel = SourceControl::default();
// Nothing is open yet, so this is the opening half, and there is no
// repository for it to read.
assert!(panel.toggle_history().is_err());
```
