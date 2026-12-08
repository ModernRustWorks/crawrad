---
id: source-control-discard-now
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::discard_now"
tags: []
signature: "pub fn discard_now (& mut self) -> Result < () , String >"
---

Does the Discard the question was about.

Nothing waiting is not an error: it is a second click on a question
already answered, and the panel must not then throw away whatever is
selected.

# Errors

When git refused, with git's own words.

# Examples

```rust
// Proved against a real repository in `src/test/source_control/test.rs`.
```
