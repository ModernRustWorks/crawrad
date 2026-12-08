---
id: ide-app-draw-ideapp-hint-tab-close
kind: doc
target_file: src/ide_app/draw.rs
line_hint: 900
author: 
created: 
title: "IdeApp::hint_tab_close"
tags: []
signature: "pub (super) fn hint_tab_close (& mut self , cx : & mut Cx , at : DVec2)"
---

Which editor tab's close button the pointer is over (#194).

A drawing laid over a button cannot see that button's own hover, so the
tab's X -- which gives its place to the unsaved dot and comes back under
the mouse -- is told from the rect the draw recorded.
