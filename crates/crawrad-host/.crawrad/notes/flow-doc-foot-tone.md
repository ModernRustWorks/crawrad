---
id: flow-doc-foot-tone
kind: doc
target_file: src/flow_doc.rs
line_hint: 376
author: 
created: 
title: "FootTone"
tags: []
signature: "pub enum FootTone"
---

How what the foot of the canvas says is to be shown.

# Examples

```rust
use crawrad_host::flow_doc::{FootTone, foot};

assert_eq!(foot(None, None).1, FootTone::Quiet);
```
