---
id: ide-app-mcp-host-designer-stage-the-designer
kind: doc
target_file: src/ide_app/mcp_host/designer.rs
line_hint: 125
author: 
created: 
title: "stage_the_designer"
tags: []
signature: "fn stage_the_designer (& mut self , name : & str , args : & Value)"
---

Shows the gesture before performing it.

Design for every design mutation, and the Palette, filtered to the class, when
a component is being placed (issue #52).

Measured on 03/12/2026: the `designer.*` MCP tools never went through
`check_action_preconditions`, so the `ViewAffinity::Design` declared on
`component.add` had no effect on this path. A design mutation sent while the
IDE sat in Code changed the form and showed nothing. The issue assumed the view
was already handled and only the palette was missing; both were missing.

It is a method of `Live` rather than a free function taking `&mut IdeApp`
because `mcp_host` is under a DECREASING ratchet (ADR 0044, issue #242): that
file is meant to shrink until it can be deleted, and a new `IdeApp` mention
would have pushed it the wrong way for no gain -- `Live` already holds the app.

Two decisions the issue left open, made here rather than assumed:

1. **Only placing brings the palette up.** Renaming, reordering and deleting
   are not palette gestures -- you rename in the Inspector and delete on the
   canvas -- so forcing the palette there would be ritual, not truth.
2. **The filter is left showing the class just placed**, not restored. The
   panel is the record of what happened; clearing it erases the evidence a
   second after it appears, and the next placement sets it again anyway.

It ENSURES instead of refusing because the tool can perform the gesture itself:
refusing a correctable view would only cost a second call to reach the same
state. A CODE tool sent while the designer is up still refuses -- there the
agent asked for something the current view cannot do.
