---
kind: doc
id: targets-makepad-components-codegen-makepadcomponentcodegen-needs-dim-overlay
---

Whether this component greys out through a sibling layer instead of itself.

Answered by the component, never by a list in the middle: adding a component
costs creating ONE file, and a central `matches!` over the catalogue is the
double maintenance point the class-dispatch gate exists to stop. This method
first went in as such a list, and the gate was right to refuse it.

False by default, because a class that can grey itself must not also carry a
layer: it would double the effect.

# Examples

```
use crawrad_codegen::targets::makepad::components::needs_dim_overlay;

assert!(needs_dim_overlay("Label"));
assert!(!needs_dim_overlay("Button"));
```

A component answers true when its id lands on an upstream `View` (or on
`RoundedView` / `RectView`, which are `<ViewBase>`, or on `LinkLabel`).
`view.rs` does not override `set_disabled`, and the default in
`widget.rs:138` is an EMPTY BODY, so `enabled::apply` is accepted and
discarded with no error - the same trap as `set_visible` in
`needs_visibility_wrapper`.

`Button` answers false: `button.rs` overrides `set_disabled` over an animator
and `ButtonRef::set_enabled` also stops the clicks.
