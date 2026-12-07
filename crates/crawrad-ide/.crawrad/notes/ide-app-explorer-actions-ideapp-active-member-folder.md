---
id: ide-app-explorer-actions-ideapp-active-member-folder
kind: doc
target_file: src/ide_app/explorer_actions.rs
line_hint: 96
author: 
created: 
title: "IdeApp::active_member_folder"
tags: []
signature: "pub (crate) fn active_member_folder (& self) -> Option < std :: path :: PathBuf >"
---

The folder of the project Run works on: the member, not the workspace.

`alvo_do_cargo` works the member out and then keeps only the package name.
What a project declares about itself (#182: the platforms it builds for, and
the one it last ran for) lives in the member's own `Cargo.toml` and
`.crawrad/`, so that folder is needed by name.
