---
id: source-control-filerow
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "FileRow"
tags: []
signature: "pub struct FileRow"
---

One file in one list, ready to draw (#153).

The name and the folders are apart because the panel draws the name in
full and the folders dimmed behind it. The path keeps git's spelling,
with forward slashes, because every command takes it back unchanged.

# Examples

```rust
// Built by `row_of`; see `src/test/source_control/test.rs`.
```
