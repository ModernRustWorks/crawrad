---
id: lints-read-setting
kind: doc
target_file: src/lints.rs
line_hint: 233
author: 
created: 
title: "read_setting"
tags: []
signature: "fn read_setting (tool : & str , name : & str , setting : & toml_edit :: Item) -> Option < Lint >"
---

One entry of a tool's table, in either of the two shapes the manifest has.

`name = "warn"` is the short one. `name = { level = "warn", priority = -1 }`
is the long one. A level word cargo would not take is skipped rather than
guessed at: the page shows what IS set, and a page that invented a level
would offer to "keep" a setting that never worked.
