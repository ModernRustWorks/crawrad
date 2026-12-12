---
id: refusal-text
kind: doc
target_file: src/lib.rs
line_hint: 6830
author: 
created: 
title: "refusal_text"
tags: []
signature: "pub fn refusal_text (action_id : & str , label : & str , on : bool , ctx : & Context) -> Option < String >"
---

Why `action_id`, labelled `label`, is refused in `ctx`; `None` when `on`.

The sentence an agent or the MCP gets instead of a silent no: what the
action still needs, when its catalogue entry says, or that it is not
available now. Moved out of the IDE shell, which keeps only the parts that
read its own state (the capability registry, an open modal).

# Examples

```
use crawrad_actions::{refusal_text, Args, Author, Context, Project};
let (registry, clipboard) = (crawrad_registry::Registry::builtin(), Default::default());
let ctx = Context {
    doc: None,
    registry: &registry,
    clipboard: &clipboard,
    args: Args::none(),
    project: Project::default(),
    author: Author::User,
    editor_dirty: false,
    text: Default::default(),
};
assert_eq!(refusal_text("file.save", "Save", true, &ctx), None);
assert!(refusal_text("no.such", "Thing", false, &ctx).unwrap().contains("not available"));
```
