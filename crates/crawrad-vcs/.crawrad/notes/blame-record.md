---
id: blame-record
kind: doc
target_file: src/blame.rs
line_hint: 140
author: 
created: 
title: "record"
tags: []
signature: "fn record (line : & str) -> Option < (& str , usize) >"
---

A record's first line: a full hash, then the original, final and count.

Gives the hash and the FINAL line number. A field line such as
`author Ada` is not one of these, which is what the hash's shape decides.
