---
id: source-control-folder-room
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "folder_room"
tags: []
signature: "pub fn folder_room (name : & str) -> usize"
---

The folder's room on a row whose name is `name`.

The name is never cut: it is the thing the person is looking for. The folder
gets what the name leaves, and nothing at all when the name leaves nothing --
a file with a very long name shows no folder rather than a row whose buttons
have been pushed off the panel.

A character of the name costs more than one of the folder: the name is drawn
in the code font at 9.0 and the folder in the plain one at 8.0. Counting both
as one let a long name cut the Stage button in half, measured on the running
IDE.

# Examples

```rust
use crawrad_host::source_control::folder_room;

assert!(folder_room("a.rs") > folder_room("a_much_longer_name.rs"));
```
