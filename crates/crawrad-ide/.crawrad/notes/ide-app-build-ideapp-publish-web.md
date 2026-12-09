---
id: ide-app-build-ideapp-publish-web
kind: doc
target_file: src/ide_app/build.rs
line_hint: 660
author: 
created: 
title: "IdeApp::publish_web"
tags: []
signature: "pub (super) fn publish_web (& mut self , cx : & mut Cx)"
---

Publishes the active web project as a plain folder (#156).

Into `<project>/publish`, and not into `target/`: `cargo clean` empties
`target/`, and a published page that disappears when somebody cleans the
build is not published at all. `publish` is beside the project's own source,
where a person expects to find what they are about to upload.

The page itself is the one the dev server already serves —
`crawrad_project::web_run::publish` builds it and copies it — so there is
one page, not two that can disagree. This only chooses the folder and says
where it went.

Three refusals before any of that, each in its own words: no Cargo project
open, no project selected, and a project that does not build for the browser
— which is the honest answer for a desktop-only project, and names the
Web platform as the thing to choose first.
