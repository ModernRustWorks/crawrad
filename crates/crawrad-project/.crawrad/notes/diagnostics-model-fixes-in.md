---
id: diagnostics-model-fixes-in
kind: doc
target_file: src/diagnostics_model.rs
line_hint: 514
author: 
created: 
title: "fixes_in"
tags: []
signature: "fn fixes_in (children : & [CargoMessage]) -> Vec < Fix >"
---

The fixes among a message's children.

A child with no replacement is a NOTE, not an offer: cargo explains which
lint fired and where it was switched on through the same list.
