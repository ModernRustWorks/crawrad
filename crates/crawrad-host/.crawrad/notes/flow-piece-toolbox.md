---
id: flow-piece-toolbox
kind: doc
target_file: src/flow_piece.rs
line_hint: 10
author: 
created: 
title: "TOOLBOX"
tags: []
signature: "pub const TOOLBOX: [(&str, &str); 2] = [(\"Shape\", \"Box\"), (\"Label\", \"Text\")]"
---

The Toolbox while a scene is open: the class of the icon, and the name.

# Examples

```rust
use crawrad_host::flow_piece::TOOLBOX;

assert_eq!(TOOLBOX[0].1, "Box");
```
