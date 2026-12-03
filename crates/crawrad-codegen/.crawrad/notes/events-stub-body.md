---
id: events-stub-body
kind: doc
target_file: src/events.rs
line_hint: 108
author: 
created: 
title: "stub_body"
tags: []
signature: "pub fn stub_body (name : & str) -> String"
---

The body a freshly generated handler carries, for every target.

# Examples

```rust
use crawrad_codegen::events::stub_body;

let body = stub_body("toggle_visible");
assert!(body.contains("todo!"));
assert!(body.contains("toggle_visible"));
```

It used to be blank, and that blankness cost two debugging sessions on the same
day (issues #50 and #68). Copying an example's `.crawform` brings the
components across while the handler bodies stay behind in the example's own
user file -- which CrawRAD must never overwrite, and that part is right. What
was wrong is the silence: the form looked correct, every button was wired, each
click ran an empty function, and nothing happened. One session began by
measuring zero changed pixels on a click, which would have sent anyone hunting
a binding bug that did not exist.

`todo!` turns the silence into a sentence naming the handler.

The question lives outside the targets for the reason the stub writers already
state about `method_params`: three copies of one answer diverge. Before
03/12/2026 there were exactly three.
