---
id: clock-time-of-day
kind: doc
target_file: src/clock.rs
line_hint: 1
author: 
created: 
title: "time_of_day"
tags: []
signature: "pub fn time_of_day () -> String"
---

The time now where the person is, as `HH:MM:SS`.

# Examples

```rust
assert_eq!(crawrad_runtime::clock::time_of_day().len(), 8);
```
