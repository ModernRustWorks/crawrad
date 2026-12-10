---
id: pty-point
kind: doc
target_file: src/pty.rs
line_hint: 377
author: 
created: 
title: "point"
tags: []
signature: "fn point (line : i32 , column : usize) -> alacritty_terminal :: index :: Point"
---

A cell of the grid, the way `alacritty_terminal` addresses one.

A negative `line` is scrollback, which is the convention the whole crate
already uses -- see [`LiveTerminal::lines_from`].
