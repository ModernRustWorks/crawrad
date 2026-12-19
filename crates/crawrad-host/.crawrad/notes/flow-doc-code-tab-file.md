---
id: flow-doc-code-tab-file
kind: doc
target_file: src/flow_doc.rs
line_hint: 1
author: 
created: 
title: "code_tab_file"
tags: []
signature: "pub fn code_tab_file(center : crate :: ViewCenter , flow : Option < & FlowDoc > , active : Option < & Path > ,) -> Option < PathBuf >"
---

What the Code tab opens: the flow's selected scene, or the form's unit.

# Examples

```rust
use std::path::{Path, PathBuf};
use crawrad_host::ViewCenter;
use crawrad_host::flow_doc::code_tab_file;

let form = Path::new("src/form_main.crawform");
assert_eq!(code_tab_file(ViewCenter::Design, None, Some(form)), Some(PathBuf::from("src/form_main.rs")));
assert_eq!(code_tab_file(ViewCenter::Flow, None, None), None);
```
