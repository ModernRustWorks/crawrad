---
id: group-frame-crawradgroupframe
kind: doc
target_file: src/group_frame.rs
line_hint: 56
author: 
created: 
title: "CrawradGroupFrame"
tags: []
signature: "pub struct CrawradGroupFrame"
---

A GroupBox's outline, with its caption sitting in a gap of the top line.

It fills the `View` that holds the GroupBox's children and draws nothing
behind them: a GroupBox shows what is under it, as in the designer (#420).

# Examples

```rust,no_run
// Makepad widgets require the Makepad application runtime.
use crawrad_runtime_makepad::group_frame::CrawradGroupFrame;

fn check_widget(w: &CrawradGroupFrame) {
    let _ = w;
}
```
