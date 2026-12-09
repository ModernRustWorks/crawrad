---
id: source-control-history-left-over
kind: doc
target_file: src/source_control.rs
line_hint: 800
author: 
created: 
title: "SourceControl::history_left_over"
tags: []
signature: "pub fn history_left_over (& self) -> String"
---

The sentence under the rows, empty when there is nothing to say.

A list that stops at twelve without saying so looks like a repository with
twelve commits in it. It does not offer a way to see the older ones yet, and
says that rather than pretending: scrolling the history is the next brick of
#153.

# Examples

```rust
use crawrad_host::source_control::SourceControl;

assert_eq!(SourceControl::default().history_left_over(), "");
```
