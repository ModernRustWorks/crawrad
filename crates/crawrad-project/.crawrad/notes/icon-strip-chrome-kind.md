---
id: icon-strip-chrome-kind
kind: doc
target_file: src/icon_strip.rs
line_hint: 44
author: 
created: 
title: "chrome_kind"
tags: []
signature: "pub fn chrome_kind (role : crate :: icons :: Chrome) -> f64"
---

The cell a chrome role occupies in the icon strip (#181).

One strip carries three blocks: the catalogue's class icons, then the IDE's 49
chrome roles, then the icons a package brought in. Chrome sits before the
extras so its index is a constant: an extra's index moves when a package is
installed, and a toolbar button must not.

# Panics

Never in practice: it panics only if a `Chrome` variant is missing from
`Chrome::ALL`, which `the_chrome_roles_are_all_in_all` refuses.

# Examples

```rust
use crawrad_project::icons::Chrome;
use crawrad_project::icon_strip::chrome_kind;

// Two roles never share a cell.
assert_ne!(chrome_kind(Chrome::Undo), chrome_kind(Chrome::Redo));
```
