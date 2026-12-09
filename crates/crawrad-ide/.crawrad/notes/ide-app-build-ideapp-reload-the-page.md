---
id: ide-app-build-ideapp-reload-the-page
kind: doc
target_file: src/ide_app/build.rs
line_hint: 136
author: 
created: 
title: "IdeApp::reload_the_page"
tags: []
signature: "fn reload_the_page (& mut self)"
---

A save, with a page already in the browser, builds again and reloads it
(#155).

Only while something is being served. With no page there is nothing to
reload, and a save on a desktop project must cost exactly what it cost
before.

The sentence is **added** to the one the save wrote, never instead of it.
The person asked to save, and that is the answer they are waiting for; the
rebuild is something the IDE decided to do for them, and it says so second.

Both doors lead here — a form saved and a code file saved — because the
issue asks for both, and a rule that holds for one of two saves is a rule
nobody can predict.

The reload itself is not ours: `auto_reload.js` ships with Makepad, the
served page carries it, and it long-polls `/$watch` on our own small
server. We change bytes in the folder and move a number; the page decides
what to do about it.
