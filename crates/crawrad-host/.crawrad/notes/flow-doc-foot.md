---
id: flow-doc-foot
kind: doc
target_file: src/flow_doc.rs
line_hint: 376
author: 
created: 
title: "foot"
tags: []
signature: "pub fn foot(flow: Option<&FlowDoc>, form: Option<(String, (usize, usize))>) -> (String, FootTone)"
---

What the foot of the canvas says: of the open flow, or of the form.

# Examples

```rust
use crawrad_host::flow_doc::{FootTone, foot};

let form = Some(("1 error".to_string(), (1, 0)));
assert_eq!(foot(None, form), ("Form check \u{00b7} 1 error".to_string(), FootTone::Error));
```
