---
id: clock-today
kind: doc
target_file: src/clock.rs
line_hint: 1
author: 
created: 
title: "today"
tags: []
signature: "pub fn today () -> String"
---

The date of today where the person is, as `YYYY-MM-DD`.

It is what a DateTimePicker takes in `date_time` and what a date field of a Dataset
keeps, so a new record starts on the day it is made.

# Examples

```rust
let day = crawrad_runtime::clock::today();
assert!(day.as_str() > "2020-01-01");
```
