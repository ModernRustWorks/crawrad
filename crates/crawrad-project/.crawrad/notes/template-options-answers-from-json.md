---
id: template-options-answers-from-json
kind: doc
target_file: src/template_options.rs
line_hint: 85
author: 
created: 
title: "answers_from_json"
tags: []
signature: "pub fn answers_from_json (value : Option < & serde_json :: Value >) -> Result < Answers , String >"
---

Parses an optional JSON value into [`Answers`], expecting a string map.

# Errors

Returns an error if `value` is neither `null` nor a JSON object whose
values are all strings.

# Examples

```rust
use crawrad_project::template_options::answers_from_json;
use serde_json::json;

let val = json!({ "players": "computer" });
let parsed = answers_from_json(Some(&val)).unwrap();
assert_eq!(parsed["players"], "computer");
```
