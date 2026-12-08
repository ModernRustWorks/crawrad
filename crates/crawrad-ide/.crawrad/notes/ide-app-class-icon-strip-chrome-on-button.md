---
id: ide-app-class-icon-strip-chrome-on-button
kind: doc
target_file: src/ide_app/class_icon_strip.rs
line_hint: 150
author: 
created: 
title: "chrome_on_button"
tags: []
signature: "pub (super) fn chrome_on_button (cx : & mut Cx , item : & WidgetRef , button : & [LiveId] , role : Chrome , brush : & (Texture , f64))"
---

Draws a chrome role into the icon of a button that lives inside an item
(#194).

The path from an item to its drawing was written out at every call site;
one place knows it now.
