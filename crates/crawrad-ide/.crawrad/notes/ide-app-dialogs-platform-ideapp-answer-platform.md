---
id: ide-app-dialogs-platform-ideapp-answer-platform
kind: doc
target_file: src/ide_app/dialogs/platform.rs
line_hint: 75
author: 
created: 
title: "IdeApp::answer_platform"
tags: []
signature: "pub (in super :: super) fn answer_platform (& mut self , cx : & mut Cx , actions : & Actions)"
---

Takes the answer to **Run on which platform?** and runs (#182).

The answer is written into the project first, so the next Run does not ask.
Cancel answers nothing and runs nothing: the question comes back at the next
Run, which is what cancelling means.
