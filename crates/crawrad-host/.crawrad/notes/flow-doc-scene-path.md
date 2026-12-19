---
id: flow-doc-scene-path
kind: doc
target_file: src/flow_doc.rs
line_hint: 50
author: 
created: 
title: "FlowDoc::scene_path"
tags: []
signature: "pub fn scene_path(&self, i: usize) -> Option<PathBuf>"
---

The Rust source file of scene `i`, next to the `.crawflow`.

# Examples

```rust,no_run
use std::path::Path;
use crawrad_host::flow_doc::FlowDoc;

let doc = FlowDoc::open(Path::new("game.crawflow")).unwrap();
let _path = doc.scene_path(0);
```
