---
id: color-scheme-file-read-file
kind: doc
target_file: src/color_scheme_file.rs
line_hint: 160
author: 
created: 
title: "read_file"
tags: []
signature: "pub fn read_file (path : & std :: path :: Path) -> Result < ImportedScheme , String >"
---

Reads an editor colour scheme from a file on disk (#164).

The shell picks the path and shows the phrase; what goes in the file, and
what a broken one says, is decided here.

# Errors

A phrase for the status bar.

# Examples

```rust
// Both halves of the trip live beside each other on purpose.
```
