---
id: conflict-marker
kind: doc
target_file: src/conflict.rs
line_hint: 302
author: 
created: 
title: "marker"
tags: []
signature: "fn marker (line : & str , ch : u8) -> Option < & str >"
---

The label after a marker of `ch`, when the line IS one.

**Exactly seven** of the character, then a space or the end of the line:
git's own rule. Eight is not a marker and six is not either, which is what
lets a file that talks about conflicts hold such a line safely.
