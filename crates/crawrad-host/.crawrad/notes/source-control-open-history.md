---
id: source-control-open-history
kind: doc
target_file: src/source_control.rs
line_hint: 740
author: 
created: 
title: "SourceControl::open_history"
tags: []
signature: "pub fn open_history (& mut self) -> Result < () , String >"
---

Opens the branch's history, reading git when it does.

Read on OPENING and not kept up to date: a commit made in a terminal beside
the IDE is there the next time the list is opened, which is the same decision
the branch menu takes, and for the same reason -- a panel that ran `git log`
every frame would run it for ever.

One more commit than the list can draw is asked for, so `history_left_over`
can say that there are older ones without reading the whole repository to
count them.

# Errors

A phrase for the status bar. A folder outside a repository is one of them; a
repository before its first commit is NOT -- it opens, empty.

# Examples

```rust
use crawrad_host::source_control::SourceControl;

// With no folder open there is no repository to read.
assert!(SourceControl::default().open_history().is_err());
```
