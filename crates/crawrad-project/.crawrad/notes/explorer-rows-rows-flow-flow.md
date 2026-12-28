---
id: explorer-rows-rows-flow-flow
kind: doc
target_file: src/explorer_rows/rows/flow.rs
line_hint: 11
author: 
created: 
title: "Flow"
tags: []
signature: "pub struct Flow"
---

One game flow of a member.

# Examples

```rust
use std::path::Path;
use crawrad_project::explorer_rows::rows::flow::Flow;
use crawrad_project::explorer_rows::row::ExplorerRow;

let flow = Flow::new(Path::new("game.crawflow"), "game.crawflow");
assert_eq!(flow.text(), "game.crawflow");
```
