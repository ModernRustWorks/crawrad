---
id: ide-app-dialogs-platform-ideapp-draw-platform
kind: doc
target_file: src/ide_app/dialogs/platform.rs
line_hint: 48
author: 
created: 
title: "IdeApp::draw_platform"
tags: []
signature: "pub (in super :: super) fn draw_platform (& mut self , cx : & mut Cx)"
---

Draws the **Run on which platform?** dialog (#182).

One button per family the project DECLARES: offering a platform it cannot
build for would be a button that only ever says no.
