---
id: desktop-desktop-leave-project
kind: doc
target_file: src/desktop.rs
line_hint: 137
author: 
created: 
title: "Desktop::leave_project"
tags: []
signature: "pub fn leave_project (root : & Path)"
---

Takes a project's desktop out of the project, once.

Older versions wrote `<project>/.crawrad/desktop.txt`. This reads that file
one last time, keeps it where desktops now live, and removes it -- leaving
litter in somebody's repository would be the same mistake wearing a
different hat.

Called whenever a project opens, and NOT only when desktops are being saved:
a person who turns the setting off must still get their repository back.

Anything that fails is left as it was. This is housekeeping, and it never
stands between a person and their project.

The folder that held the file is removed too, but only if it held nothing
else: a project may keep its own notes under `.crawrad`, and `remove_dir`
refuses a folder that is not empty, which is exactly the answer wanted.

# Examples

```rust
// Proved against real folders in `src/test/desktop/test.rs`.
```
