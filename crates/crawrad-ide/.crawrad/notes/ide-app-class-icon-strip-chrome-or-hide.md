---
id: ide-app-class-icon-strip-chrome-or-hide
kind: doc
target_file: src/ide_app/class_icon_strip.rs
line_hint: 120
author: 
created: 
title: "chrome_or_hide"
tags: []
signature: "pub (super) fn chrome_or_hide (cx : & mut Cx , view : & ViewRef , role : Option < Chrome > , brush : & (Texture , f64))"
---

Draws a chrome role into a view, or hides the view when there is none
(#194).

Hiding is how "nothing" is said now: the label version wrote an empty
string into the same slot, which is a space the layout still paid for.
