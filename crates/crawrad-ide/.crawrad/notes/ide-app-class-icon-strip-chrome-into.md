---
id: ide-app-class-icon-strip-chrome-into
kind: doc
target_file: src/ide_app/class_icon_strip.rs
line_hint: 80
author: 
created: 
title: "chrome_into"
tags: []
signature: "pub (super) fn chrome_into (cx : & mut Cx , view : & ViewRef , role : Chrome , strip : & Texture , count : f64)"
---

Paints a chrome role into a view, given the strip and its cell count.

The chrome drawings ride in the class icons' strip, in a block of their own
(#181), so one texture serves both.
