---
id: paint-run-for-screen
kind: doc
target_file: src/paint.rs
line_hint: 205
author: 
created: 
title: "for_screen"
tags: []
signature: "pub fn for_screen (self) -> crawrad_term_screen :: TermRun"
---

This run in the screen's terms, the ones the view draws.

The view is MIT and ships in user apps; this engine is GPL. They meet in
`crawrad-term-screen`, which both can take, so the engine hands over a
screen the view draws as it is. Underline keeps only whether there is
one: the view draws a single line.

# Examples

```
use crawrad_terminal::paint::{Run, Style};
let run = Run { text: "ok".into(), style: Style::default() };
let drawn = run.for_screen();
assert_eq!(drawn.text, "ok");
assert_eq!(drawn.ink, crawrad_term_screen::TermInk::Foreground);
```
