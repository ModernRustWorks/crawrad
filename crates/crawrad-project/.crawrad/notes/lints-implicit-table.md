---
id: lints-implicit-table
kind: doc
target_file: src/lints.rs
line_hint: 226
author: 
created: 
title: "implicit_table"
tags: []
signature: "fn implicit_table () -> toml_edit :: Item"
---

A table that is not written as a header of its own.

`[lints.rust]` is what a person writes; an empty `[lints]` above it is
noise this never adds.
