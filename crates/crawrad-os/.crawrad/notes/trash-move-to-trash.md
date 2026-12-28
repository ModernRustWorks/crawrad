---
id: trash-move-to-trash
kind: doc
target_file: src/trash.rs
line_hint: 22
author: 
created: 
title: "move_to_trash"
tags: []
signature: "pub fn move_to_trash (item : & Path) -> io :: Result < () >"
---

Moves a file or a folder to the Recycle Bin or the Trash.

On Windows the shell does it, and asks first where a drive has no bin. On
macOS it is `NSFileManager`. On Linux it follows the freedesktop Trash
specification, in the home Trash or at the top of the item's own disk.

# Errors

When the item is missing or the system refuses. The item then stays where it
is: nothing is deleted for good instead.

# Examples

```rust
use crawrad_os::trash::move_to_trash;
use std::path::Path;

assert!(move_to_trash(Path::new("no-such-file.rs")).is_err());
```
