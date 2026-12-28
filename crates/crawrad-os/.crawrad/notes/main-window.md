---
id: main-window
kind: doc
target_file: src/lib.rs
line_hint: 266
author: 
created: 
title: "main_window"
tags: []
signature: "fn main_window () -> Option < windows_sys :: Win32 :: Foundation :: HWND >"
---

The one top-level window this process owns, if there is exactly one.

Exactly one, and the strictness is deliberate: this crate has no way to
know which of two windows the caller meant, and moving the wrong one is
worse than moving none. The IDE has a single window — its dialogs are
views inside it, not windows of their own — so the ambiguous case means
something unexpected is on screen, and the caller falls back.

`EnumThreadWindows` and not `GetActiveWindow`: a native file dialog is
modal and owned, and it would be the active one while it is up. Owned
windows are filtered out below.

Visible windows first. While none is shown yet, the one window with a sizing
frame counts too (#405). A generated app that sits idle gets no event after
its window appears, so a lookup that waited for visibility found the window
only while it was already maximizing: too late for the work-area limit to
apply. The sizing frame is what tells the real window apart from the
invisible message window a toolkit may keep.
