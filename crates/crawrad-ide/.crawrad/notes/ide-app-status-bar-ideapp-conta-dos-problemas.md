---
id: ide-app-status-bar-ideapp-conta-dos-problemas
kind: doc
target_file: src/ide_app/status_bar.rs
line_hint: 124
author: 
created: 
title: "IdeApp::conta_dos_problemas"
tags: []
signature: "fn conta_dos_problemas (& self) -> (String , String)"
---

Formats current error and warning counts for status bar display.

Once rust-analyzer spoke, the count of the Problems panel's own list, so the bar
and the panel never disagree; the last build's before it speaks; `—` before
either.
