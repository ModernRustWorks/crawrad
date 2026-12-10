---
id: paint-underline-of
kind: doc
target_file: src/paint.rs
line_hint: 187
author: 
created: 
title: "underline_of"
tags: []
signature: "fn underline_of (flags : Flags) -> Underline"
---

Which underline the flags ask for, the most specific first.

`DOUBLE_UNDERLINE` and `UNDERLINE` can both be set; the order here is what
decides, and double is the one the program asked for last.
