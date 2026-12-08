---
id: ide-app-actions-terminal-ideapp-refresh-terminal
kind: doc
target_file: src/ide_app/actions/terminal.rs
line_hint: 149
author: 
created: 
title: "IdeApp::refresh_terminal"
tags: []
signature: "pub (crate) fn refresh_terminal (& mut self , cx : & mut Cx)"
---

Shows what the running shell has written since the last frame (#168).

Only when it CHANGED: writing the same text every frame would ask Makepad
to redraw for ever, and an idle terminal would cost a core.
