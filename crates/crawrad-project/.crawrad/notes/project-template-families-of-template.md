---
id: project-template-families-of-template
kind: doc
target_file: src/project_template.rs
line_hint: 253
author: 
created: 
title: "families_of_template"
tags: []
signature: "pub fn families_of_template (template_id : & str) -> & 'static [PlatformFamily]"
---

The platform families a New Project template produces (#182).

`TEMPLATES` is the single list this reads, so a template added there is
covered without touching this function. An id this IDE does not know produces
a desktop project, which is what the writer's own fallback branch does.

# Examples

```rust
use crawrad_project::platforms::PlatformFamily;
use crawrad_project::project_template::families_of_template;

assert_eq!(
    families_of_template("multi_platform_app"),
    &[PlatformFamily::Desktop, PlatformFamily::Web]
);
// An unknown template is a desktop project.
assert_eq!(
    families_of_template("no_such_template"),
    &[PlatformFamily::Desktop]
);
```
