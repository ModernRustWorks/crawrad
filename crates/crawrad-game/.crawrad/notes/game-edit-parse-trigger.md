---
id: game-edit-parse-trigger
kind: doc
target_file: src/edit.rs
line_hint: 141
author: 
created: 
title: "parse_trigger"
tags: []
signature: "pub fn parse_trigger(text : & str) -> Result < Trigger , String >"
---

Parses a trigger string such as `Key Space`, `After 3 s`, or `If handler_name`.

# Errors

Returns an error listing the three valid trigger forms when `text` cannot be parsed.

# Examples

```rust
use crawrad_game::{Key, Trigger, parse_trigger};

assert_eq!(parse_trigger("Key Space").unwrap(), Trigger::Key(Key::Space));
assert_eq!(parse_trigger("After 3 s").unwrap(), Trigger::Timer(3.0));
assert_eq!(parse_trigger("If ready").unwrap(), Trigger::Condition("ready".into()));
```
