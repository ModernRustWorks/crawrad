---
id: flow-doc-target
kind: doc
target_file: src/flow_doc.rs
line_hint: 1
author: 
created: 
title: "FlowDoc::target"
tags: []
signature: "pub fn target(& self , scene : usize , handler : Option < String > ,) -> Result < (PathBuf , Option < String >) , String >"
---

What a double-click opens: the scene's file and the handler to land on.

# Errors

The scene does not exist, or its file is not generated yet.

# Examples

```rust,no_run
use std::path::Path;
use crawrad_host::flow_doc::FlowDoc;

let doc = FlowDoc::open(Path::new("game.crawflow")).unwrap();
match doc.target(1, Some("playing_update".into())) {
    Ok((file, handler)) => println!("{} {handler:?}", file.display()),
    Err(said) => println!("{said}"),
}
```
