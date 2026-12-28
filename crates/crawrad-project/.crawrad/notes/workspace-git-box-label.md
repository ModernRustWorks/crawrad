---
id: workspace-git-box-label
kind: doc
target_file: src/workspace.rs
line_hint: 2313
author: 
created: 
title: "git_box_label"
tags: []
signature: "pub fn git_box_label (inside_a_repository : bool) -> & 'static str"
---

The New Project git box's words: what it will do at this location.

Ticked by default, "Create git repository" promised a repository even
where none would be made, because the location is already inside one;
there the box is cleared and says so (#368).

# Examples

```rust
use crawrad_project::workspace::git_box_label;

assert_eq!(git_box_label(false), "Create git repository");
assert_eq!(git_box_label(true), "Already in a git repository");
```
