---
id: targets-makepad-components-codegen-fills-background
kind: doc
target_file: src/targets/makepad/components/codegen.rs
line_hint: 54
author: 
created: 
title: "fills_background"
tags: []
signature: "fn fills_background (& self , _node : & Node) -> Option < String >"
---

What this class paints BEHIND the children it holds, in the generated app.

`None` is the honest default: most classes hold nothing, or paint nothing a
child could sit on. A container answers with what the application really
paints -- the user's own `Color` when `ParentColor` is off, else the class's
own chrome.

The floating label of the `Edit` (#33) cuts its patch out of this colour. A
wrong answer here is not a subtlety: it is a rectangle of the wrong dark
sitting on the field's top border, which is exactly what was measured in
pixels on 06/12/2026 -- a patch of the form's `#242424` over a `Panel` that
the app paints `#252538`.

The question is deliberately NOT
[`crate::targets::shared::parenting::paints_own_background`]. That one answers
the RAD rule about whose colour WINS; a `Panel` with `ParentColor` on still
paints its own chrome, and the child still has that behind it.
