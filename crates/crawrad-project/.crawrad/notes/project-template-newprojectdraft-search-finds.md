---
id: project-template-newprojectdraft-search-finds
kind: doc
target_file: src/project_template.rs
line_hint: 1338
author: 
created: 
title: "search_finds"
tags: []
signature: "pub fn search_finds (& self) -> bool"
---

Whether the dialog has a template to show and to create from.

It is `false` only when the built-in cards are on screen and the search matches
none of them. Custom templates and the options wizard have their own choice.

# Examples

```rust
use crawrad_project::project_template::template_for_search;

// What it asks about the built-in cards.
assert!(template_for_search(0, "no such template").is_none());
```
