---
id: ide-app-history-ideapp-open-against-commit
kind: doc
target_file: src/ide_app/history.rs
line_hint: 70
author: 
created: 
title: "IdeApp::open_against_commit"
tags: []
signature: "pub (super) fn open_against_commit (& mut self , cx : & mut Cx , file : PathBuf)"
---

Opens the file against the commit, in the centre.

The committed side on the left, the working side on the right — the same
centre view the local history uses, with one side injected. There is no
second diff screen to drift from this one.

Without a repository there is nothing to compare against, and the plain file
is still the honest answer: that is what a click on a panel row did before
this existed.

# Examples

```rust
// Driven from the Source Control panel: a click on a file row.
```
