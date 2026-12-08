---
id: status-parse
kind: doc
target_file: src/status.rs
line_hint: 1
author: 
created: 
title: "parse"
tags: []
signature: "pub fn parse (text : & str) -> Status"
---

Reads `git status --porcelain=v2 --branch` output (#153).

The format's own guarantee is that a reader may skip lines it does not
know, so anything unrecognised is skipped rather than guessed at.

# Examples

```rust
use crawrad_vcs::status::parse;

let status = parse("# branch.head main\n? loose.txt\n");
assert_eq!(status.branch.as_deref(), Some("main"));
assert_eq!(status.changes.len(), 1);
```
