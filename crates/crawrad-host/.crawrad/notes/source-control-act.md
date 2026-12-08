---
id: source-control-act
kind: doc
target_file: src/source_control.rs
line_hint: 1
author: 
created: 
title: "SourceControl::act"
tags: []
signature: "pub fn act (& mut self , action : Action , paths : & [String]) -> Result < () , String >"
---

Does one of the three actions on some paths, then asks git again.

The refresh is here and not in the shell, so no button can leave the
panel showing a repository that no longer looks like that.

# Errors

When there is no repository, or when git refused -- with git's own
message, never a sentence of ours over the top of it.

# Examples

```rust
// Proved against a real repository in `src/test/source_control/test.rs`.
```
