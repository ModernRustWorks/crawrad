---
id: commands-committed
kind: doc
target_file: src/commands.rs
line_hint: 1
author: 
created: 
title: "committed"
tags: []
signature: "pub fn committed (root : & Path , path : & str) -> Option < String >"
---

The file as the last commit has it, for the editor's change bars.

`HEAD:<path>` and not `:<path>`: the index is what the NEXT commit will
carry, and a bar that disappeared the moment a change was staged would be
saying "this is committed" about something that is not. The bar means *not
in a commit yet*, and it stays until there is one.

Nothing, rather than an error, when the file is untracked, when the
repository has no commit yet, or when git could not be asked: all three mean
the same thing to a change bar, which is *there is no baseline, use the one
you had*.

# Examples

```rust
// Proved against a real repository in `src/test/commands/test.rs`.
```
