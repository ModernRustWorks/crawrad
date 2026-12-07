---
id: ide-app-dialogs-actions-ideapp-habilitar-desenhado
kind: doc
target_file: src/ide_app/dialogs/actions.rs
line_hint: 253
author: 
created: 
title: "IdeApp::habilitar_desenhado"
tags: []
signature: "pub (in super :: super) fn habilitar_desenhado (cx : & mut Cx , overlay : & WidgetRef , ligado : bool)"
---

Greys a button that draws its own icon, icon included (#181).

A Makepad button dims its own text when disabled, so an icon written AS text
followed for free. A drawing is a sibling view and has to be told.
