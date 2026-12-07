---
id: ide-app-chrome-ideapp-bar-face
kind: doc
target_file: src/ide_app/chrome.rs
line_hint: 180
author: 
created: 
title: "IdeApp::bar_face"
tags: []
signature: "pub (super) fn bar_face (& self , c : toolbar :: Command) -> WidgetRef"
---

The whole widget of a toolbar command (#181).

`bar_button` hands back the thing that takes the gesture, which for a drawn
icon is a button INSIDE an overlay. Greying has to reach the drawing too, so
it goes through the whole widget instead.
