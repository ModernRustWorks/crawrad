---
id: clock-local-date
kind: doc
target_file: src/clock.rs
line_hint: 1
author: 
created: 
title: "local_date"
tags: []
signature: "pub fn local_date () -> String"
---

The date of today where the person is, as `YYYY-MM-DD`.

# Examples

```rust
assert_eq!(crawrad_os::clock::local_date().len(), 10);
```
