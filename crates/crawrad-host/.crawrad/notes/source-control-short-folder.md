---
id: source-control-short-folder
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "short_folder"
tags: []
signature: "pub fn short_folder (folder : & str , room : usize) -> String"
---

The folder as the row shows it: the end of it, with the rest replaced.

The END, because that is the part that tells files apart -- a dozen crates
all start `crates/`. The whole path stays in `FileRow::path`, which is what
the MCP read and every command use.

What does not fit must not be sent: this Makepad decides wrapping by the
box, not by a `wrap:` on the label, and a folder that wrapped grew the row
and climbed over the one above it. Measured on the running IDE.

A room too small for a mark and a few letters gives nothing at all: the
name is never cut, so a very long name leaves the folder out rather than
push the row's buttons off the panel.

# Examples

```rust
use crawrad_host::source_control::short_folder;

assert_eq!(short_folder("src", 26), "src");
assert_eq!(short_folder("a/very/deep/folder/that/does/not/fit", 10).chars().count(), 10);
```
