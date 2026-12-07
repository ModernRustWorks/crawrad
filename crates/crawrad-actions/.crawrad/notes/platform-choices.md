---
id: platform-choices
kind: doc
target_file: src/lib.rs
line_hint: 4844
author: 
created: 
title: "platform_choices"
tags: []
signature: "fn platform_choices () -> Vec < Choice >"
---

The platform families `project.run` can be asked for (#182).

`crawrad-project` owns the model (`platforms::PlatformFamily`) and this crate
does not depend on it, so the list is written in both places. A gate over
there refuses the two from drifting apart.
