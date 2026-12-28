---
id: folders-tools-dir
kind: doc
target_file: src/folders.rs
line_hint: 1
author: 
created: 
title: "tools_dir"
tags: []
signature: "pub fn tools_dir () -> PathBuf"
---

The folder of this user where the IDE installs tools.

The folder of the IDE itself is often read only (Program Files, an AppImage, the
Store), so what the IDE installs by itself goes here:
`%LOCALAPPDATA%\\CrawRAD` on Windows, `~/.local/share/CrawRAD` elsewhere.

# Examples

```rust
assert!(crawrad_os::folders::tools_dir().ends_with("CrawRAD"));
```
