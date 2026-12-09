---
id: pty-screen
kind: doc
target_file: src/pty.rs
line_hint: 24
author: 
created: 
title: "Screen"
tags: []
signature: "type Screen = alacritty_terminal :: grid :: Grid < alacritty_terminal :: term :: cell :: Cell >"
---

The grid of cells a `Term` keeps -- the screen, and the history above it.

Named because the full path appears in three signatures, and because the
important word is not `Grid`: the history is part of the same structure,
addressed by negative line numbers.
