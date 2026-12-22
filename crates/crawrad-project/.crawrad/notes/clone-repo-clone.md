---
id: clone-repo-clone
kind: doc
target_file: src/clone_repo.rs
line_hint: 1
author: 
created: 
title: "clone"
tags: []
signature: "pub fn clone (url : & str , dest : & Path , mut on_progress : impl FnMut (& str) , cancelled : impl Fn () -> bool ,) -> Result < () , String >"
---

Runs `git clone`, telling each step it reports.

It never waits for a password in a terminal: the credential manager asks in a
window of its own, or git fails and says why.

# Errors

Git's own words. A clone that fails or is cancelled leaves no half-made folder
behind, and a folder that was already there is refused and never touched.

# Examples

```rust
use crawrad_project::clone_repo::clone;

let taken = std::env::temp_dir();
let refused = clone("a/my-app", &taken, |_| {}, || false);
assert!(refused.unwrap_err().contains("already exists"));
```
