---
id: splash-window-counts-as-application
kind: doc
target_file: src/splash_window.rs
line_hint: 160
author: 
created: 
title: "counts_as_application"
tags: []
signature: "pub(super) fn counts_as_application (hwnd : HWND, pid : u32, search : & Search, visible : bool) -> bool"
---

Decides whether a window means the application has shown up.

Pure on purpose: the `unsafe` enumeration that feeds it cannot be tested, and
this is the part that was wrong.

The console is excluded. On this Windows the console window is attributed to
the application's own pid, so the splash saw it on its first tick and closed
before painting -- and since every debug build has a console, the splash never
appeared at all (issue #107).

Measured by tracing the IDE's visible top-level windows from launch:
`ConsoleWindowClass` appears under the IDE's own pid from 205 ms onwards, and
nothing else does until Makepad's window arrives.
