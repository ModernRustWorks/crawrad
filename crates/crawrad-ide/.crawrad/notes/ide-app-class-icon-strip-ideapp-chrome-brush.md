---
id: ide-app-class-icon-strip-ideapp-chrome-brush
kind: doc
target_file: src/ide_app/class_icon_strip.rs
line_hint: 80
author: 
created: 
title: "IdeApp::chrome_brush"
tags: []
signature: "pub (super) fn chrome_brush (& mut self , cx : & mut Cx) -> (Texture , f64)"
---

The strip and how many cells it holds.

For a draw loop, which has to take them before it starts: inside the closure
`self` is already borrowed.

The chrome drawings ride in the class icons' strip, in a block of their own
(#181), so one texture serves both.
