---
id: gutter-lines
kind: doc
target_file: src/gutter.rs
line_hint: 146
author: 
created: 
title: "lines"
tags: []
signature: "fn lines (text : & str) -> Vec < & str >"
---

The lines of a text, each without its ending.

The empty piece a final newline leaves behind is dropped: a file ending in
a newline does not have one more, empty, line.
