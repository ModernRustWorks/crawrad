---
id: desktop-desktop-file-for
kind: doc
target_file: src/desktop.rs
line_hint: 126
author: 
created: 
title: "Desktop::file_for"
tags: []
signature: "pub fn file_for (root : & Path) -> Option < PathBuf >"
---

Where a project's desktop is kept, outside the project.

The window's place, the open tabs and the dock arrangement are state of this
machine and this person, not of the work. Kept inside the project they show
up as an untracked change in everyone's Source Control panel, ride into a
commit by accident, and are wiped by a `git clean`. An IDE that writes into
somebody's repository without being asked teaches them not to trust it.

The dock layout was already kept beside the IDE's own configuration; this is
the rest of the same thing, in the same place: `<config>/desktops/`.

One file per project. Its name carries the project's own name, so the folder
can be read by a person, and a hash of its path, because two projects may
both be called `app`. Two spellings of one path therefore keep two desktops
-- the cost of that is a forgotten layout, never a wrong one.

`None` when there is no configuration folder at all, which is what makes
`write` fail loudly instead of falling back into the project.

# Examples

```rust
use crawrad_project::desktop::Desktop;
use std::path::Path;

// Never inside the project.
let root = Path::new("/work/app");
if let Some(file) = Desktop::file_for(root) {
    assert!(!file.starts_with(root));
}
```
