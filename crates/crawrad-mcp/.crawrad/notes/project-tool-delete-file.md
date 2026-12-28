---
id: project-tool-delete-file
kind: doc
target_file: src/project_tool.rs
line_hint: 70
author: 
created: 
title: "delete_file"
tags: []
signature: "pub fn delete_file (root : Option < & Path > , args : & Value) -> (Answer , Vec < PathBuf >)"
---

Moves a file under the project root to the Recycle Bin and returns what went.

`project.delete_file`: removes `path`, and with a form the files it is made of;
the paths that are gone too, for the shell to close their buffers.

# Examples

```rust
use crawrad_mcp::project_tool::delete_file;
use serde_json::json;

let (ans, gone) = delete_file(None, &json!({}));
assert_eq!(ans.1, "error");
assert!(gone.is_empty());
```
