---
id: commands-discard
kind: doc
target_file: src/commands.rs
line_hint: 1
author: 
created: 
title: "discard"
tags: []
signature: "pub fn discard (root : & Path , paths : & [String]) -> Result < () , String >"
---

Throws away what is not committed in those paths (#153).

The one command here that DESTROYS the person's work, and git cannot
undo it: the content never reached a commit. The panel must ask first,
by name and by count. The local history is the only thing that may
still hold a copy.

# Errors

A phrase for the status bar, with git's own words in it.

# Examples

```rust
// It destroys work, so it is called in a repository built for the
// test and nowhere else: `src/test/commands/test.rs`.
```
