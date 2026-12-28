---
id: dialogs-environment
kind: doc
target_file: src/dialogs.rs
line_hint: 340
author:
created:
title: "ENVIRONMENT"
tags: []
signature: "pub const ENVIRONMENT : DialogSpec = DialogSpec"
---

The Environment Check: one row for each tool it looks for.

The `state` of a row says whether the tool is there; its `btn` installs that one
alone, and is hidden when there is nothing to install.

# Examples

```rust
use crawrad_mcp::dialogs::ENVIRONMENT;

let names: Vec<String> = ENVIRONMENT.expanded().into_iter().map(|c| c.name).collect();
assert!(names.contains(&"env_row_3.btn".to_string()));
```
