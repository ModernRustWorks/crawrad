---
id: flow-doc-code-file
kind: doc
target_file: src/flow_doc.rs
line_hint: 1
author: 
created: 
title: "FlowDoc::code_file"
tags: []
signature: "pub fn code_file(& self) -> Option < PathBuf >"
---

The file the Code tab opens over the flow: the selected scene's.

# Examples

```rust,no_run
use std::path::Path;
use crawrad_host::flow_doc::FlowDoc;

let doc = FlowDoc::open(Path::new("game.crawflow")).unwrap();
println!("{:?}", doc.code_file());
```
