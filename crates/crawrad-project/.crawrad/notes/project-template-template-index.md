---
id: project-template-template-index
kind: doc
target_file: src/project_template.rs
line_hint: 221
author: 
created: 
title: "template_index"
tags: []
signature: "pub fn template_index (id : & str) -> Option < usize >"
---

Returns the index in `TEMPLATES` for `id`, if present.

# Examples

```rust
use crawrad_project::project_template::{TEMPLATES, template_index};

let idx = template_index("game_app").unwrap();
assert_eq!(TEMPLATES[idx].id, "game_app");
assert_eq!(template_index("no_such_template"), None);
```
