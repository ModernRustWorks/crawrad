---
id: project-template-template-for-search
kind: doc
target_file: src/project_template.rs
line_hint: 1052
author: 
created: 
title: "template_for_search"
tags: []
signature: "pub fn template_for_search (selected : usize , query : & str) -> Option < usize >"
---

The template the New Project dialog shows while `query` is typed.

The chosen template stays while it is among the results; otherwise the first
result takes its place. `None` means that nothing matches, and the dialog says
so instead of keeping the last template's details on screen (#348).

# Examples

```rust
use crawrad_project::project_template::template_for_search;

assert_eq!(template_for_search(0, ""), Some(0));
assert_eq!(template_for_search(0, "no such template"), None);
```
