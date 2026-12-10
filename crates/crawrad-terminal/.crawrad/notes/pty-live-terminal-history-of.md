---
id: pty-live-terminal-history-of
kind: doc
target_file: src/pty.rs
line_hint: 215
author: 
created: 
title: "LiveTerminal::history_of"
tags: []
signature: "fn history_of (grid : & Screen) -> usize"
---

How much history the grid holds, from a grid already borrowed.

`scrollback` takes the lock to answer the same question; this one exists so
`lines_from` can clamp without taking it a second time.
