---
id: ide-app-debug-ideapp-remember-platform
kind: doc
target_file: src/ide_app/debug.rs
line_hint: 35
author: 
created: 
title: "IdeApp::remember_platform"
tags: []
signature: "pub (super) fn remember_platform (& mut self , key : & str) -> Result < () , String >"
---

Writes down which platform the open project is to be built for (#182).

`project.run` takes a `platform` argument so an agent or a CLI can say where
a multi-platform project goes without a dialog. The answer is remembered, so
the next Run and the next Build default to it.

# Errors

A phrase for the status bar: an unknown platform word, no project open, or a
platform this project does not declare.
