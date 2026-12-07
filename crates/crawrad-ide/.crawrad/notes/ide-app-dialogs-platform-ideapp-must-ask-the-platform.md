---
id: ide-app-dialogs-platform-ideapp-must-ask-the-platform
kind: doc
target_file: src/ide_app/dialogs/platform.rs
line_hint: 29
author: 
created: 
title: "IdeApp::must_ask_the_platform"
tags: []
signature: "pub (in super :: super) fn must_ask_the_platform (& self) -> Option < AskingPlatform >"
---

Whether this Run has to ask which platform first (#182).

Only when the open project declares more than one platform family AND nobody
has answered yet. The second Run goes straight through: being asked the same
question at every Run is what makes people stop reading dialogs.
