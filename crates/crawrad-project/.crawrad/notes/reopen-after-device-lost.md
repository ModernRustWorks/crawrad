---
id: reopen-after-device-lost
kind: doc
target_file: src/reopen.rs
line_hint: 34
author: 
created: 
title: "after_device_lost"
tags: []
signature: "pub fn after_device_lost < 'a > (reason : & str , mirror : & crate :: recover :: Mirror , edits : impl IntoIterator < Item = (& 'a Path , & 'a str) > ,) -> !"
---

Saves the unsaved files and reopens the IDE after the GPU was lost.

When Windows restarts the graphics driver (a TDR), every Direct3D call of
the running IDE fails from then on. It used to die on the next `Present`,
taking with it what was typed since the last periodic recovery copy (#363).
This copies every unsaved buffer at once, writes the reason to the crash
log without a modal box, starts a new IDE on the same project with
`--reopened-after=gpu-reset`, and ends the old one.

# Examples

```rust,no_run
// Ends the process: compiled here, never run as a doctest.
use crawrad_project::recover::Mirror;
use crawrad_project::reopen::after_device_lost;
use std::path::Path;

let mirror = Mirror::default();
let edits = [(Path::new("src/main.rs"), "fn main() {}")];
after_device_lost("the graphics driver restarted", &mirror, edits);
```
