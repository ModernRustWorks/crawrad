---
id: events-canvas
kind: doc
target_file: src/events.rs
line_hint: 200
author: 
created: 
title: "CANVAS"
tags: []
signature: "const CANVAS : & str = concat ! (\"\\n\" , include_str ! (\"../../crawrad-runtime/src/painting.rs\"))"
---

The surface definition of `OnPaint`.

**The surface of `OnPaint`** (#459): the commands the handler records,
which each target then draws. Std only, like every payload type.

The text is `crawrad_runtime::painting`. An egui project, which carries no
CrawRAD crate, gets a copy of it in each form; a Makepad one imports it, so
every form draws on the same type.
