---
id: ide-app-class-icon-strip-ideapp-paint-chrome-icon
kind: doc
target_file: src/ide_app/class_icon_strip.rs
line_hint: 80
author: 
created: 
title: "IdeApp::paint_chrome_icon"
tags: []
signature: "pub (super) fn paint_chrome_icon (& mut self , cx : & mut Cx , view : & ViewRef , role : Chrome)"
---

Draws a chrome role into a view already in hand (#181).

`write_chrome_icon` reaches its view by path from the window's root. A row
of a list or a panel of the dock cannot be reached that way, so those call
this one with the view they already hold.
