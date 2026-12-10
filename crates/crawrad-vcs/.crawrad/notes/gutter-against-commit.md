---
id: gutter-against-commit
kind: doc
target_file: src/gutter.rs
line_hint: 149
author: 
created: 
title: "against_commit"
tags: []
signature: "pub fn against_commit (root : & Path , path : & str , working : & str) -> Diff"
---

What the buffer looks like against **what the commit holds**.

The committed side comes from `git show`, through
[`crate::commands::committed`]. The working side is the BUFFER and not the
file on disk: the person is looking at what they typed, and the gutter has
to mark the line they are on before they save it.

A file the commit does not have -- one just created, one never tracked --
compares against nothing, so every line of it is an addition. That is what
git shows for a new file too.

# Examples

```rust,no_run
// A repository is needed, so this one is not run here; the end-to-end
// proof is in `src/test/gutter/test.rs`, against a real `git`.
use std::path::Path;

use crawrad_vcs::gutter::against_commit;

let diff = against_commit(Path::new("."), "README.md", "# Changed\n");
println!("{} hunks", diff.hunks().len());
```
