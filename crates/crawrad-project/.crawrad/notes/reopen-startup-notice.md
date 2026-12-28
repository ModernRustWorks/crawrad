---
id: reopen-startup-notice
kind: doc
target_file: src/reopen.rs
line_hint: 55
author: 
created: 
title: "startup_notice"
tags: []
signature: "pub fn startup_notice () -> Option < String >"
---

The first words of the status bar when the IDE starts.

After a reopen caused by a graphics driver restart, the person must read
why the window closed and came back, and that unsaved files are offered;
otherwise it is the list of extensions the catalog refused, as before.

# Examples

```rust
use crawrad_project::reopen::startup_notice;

// A test process carries no `--reopened-after` flag.
let notice = startup_notice();
assert!(notice.is_none_or(|n| !n.contains("graphics driver")));
```
