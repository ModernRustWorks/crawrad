---
id: ide-app-class-icon-strip-chrome-of-row
kind: doc
target_file: src/ide_app/class_icon_strip.rs
line_hint: 100
author: 
created: 
title: "chrome_of_row"
tags: []
signature: "pub (super) fn chrome_of_row (icon : crawrad_designer :: inspector_icon :: RowIcon) -> Chrome"
---

The chrome role an Inspector row icon is (#194).

Those four were code points of a second font set. They are names now, and
the IDE is where the two catalogues meet: it is the only crate that sees
both, because `crawrad-project`, where `Chrome` lives, depends on
`crawrad-actions`, which depends on the designer.
