---
id: ide-app-class-icon-strip-ideapp-write-chrome-icon
kind: doc
target_file: src/ide_app/class_icon_strip.rs
line_hint: 70
author: 
created: 
title: "IdeApp::write_chrome_icon"
tags: []
signature: "pub (super) fn write_chrome_icon (& mut self , cx : & mut Cx , path : & [LiveId] , role : Chrome)"
---

Draws one of the IDE's 49 chrome roles into the view at `path` (#181).

The chrome drawings ride in the same strip as the class icons, in a block of
their own, so this is the class-icon shader pointed at another cell: no
second texture and no second upload.
