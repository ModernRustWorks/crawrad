---
id: document-write-creating-folders
kind: doc
target_file: src/document.rs
line_hint: 337
author: 
created: 
title: "Write creating folders"
tags: []
signature: "pub fn write_creating_folders(path: &Path, bytes: &[u8]) -> std::io::Result<()>"
---

Writes a file, creating the folders it goes in first.

A file the IDE proposes (`project.create_file`, an agent's new module) may
live in a folder that does not exist yet. Saving it must not fail with
"the system cannot find the path specified" while the New Folder dialog
itself promises that `assets/sounds` creates both folders (#411).

# Errors

What creating a missing folder or writing the file returned: no
permission, a full disk, or a file standing where a folder should be.

# Examples

```rust
use crawrad_host::document::write_creating_folders;

let root = std::env::temp_dir().join(format!("crawrad-wcf-{}", std::process::id()));
let file = root.join("src").join("test").join("audio").join("test.rs");
write_creating_folders(&file, b"// new").unwrap();
assert_eq!(std::fs::read_to_string(&file).unwrap(), "// new");
std::fs::remove_dir_all(&root).unwrap();
```
