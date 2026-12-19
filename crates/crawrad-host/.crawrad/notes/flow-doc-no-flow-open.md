---
id: flow-doc-no-flow-open
kind: doc
target_file: src/flow_doc.rs
line_hint: 1
author: 
created: 
title: "NO_FLOW_OPEN"
tags: []
signature: "pub const NO_FLOW_OPEN : & str = \"no .crawflow is open — open one from the Explorer\""
---

The hint `view.get_flow` gives when no `.crawflow` is open.

# Examples

```rust
use crawrad_host::flow_doc::NO_FLOW_OPEN;

assert!(NO_FLOW_OPEN.contains(".crawflow"));
```
