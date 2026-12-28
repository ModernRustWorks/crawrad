---
kind: doc
id: targets-makepad-components-dim-overlay
---

Whether this class needs a sibling layer to grey itself out when disabled.

`enabled::apply` calls `WidgetRef::set_disabled`. For these classes the id
belongs to an upstream `View` (or to `RoundedView` / `RectView`, which are
`<ViewBase>`, or to `LinkLabel`), and `view.rs` does not override
`set_disabled`. The default in `widget.rs:138` is an EMPTY BODY, so the call
is accepted and discarded with no error - the same trap as `set_visible` in
`needs_visibility_wrapper`, and it hid for just as long.

`WidgetRef::set_disabled` (`widget.rs:669`) forwards to the inner widget and
does NOT descend into children, so no wrapper can carry the state down, and a
`Label` has neither an animator nor an override to drive. Repainting the
widget's own colour is no good either: nothing would know how to put the
original back, because `look::sync_com` only runs for classes that declare a
font or a background.

So the control greys out through a sibling `{name}_dim`: a `View` at the
component's own rect, of the colour painted behind it
(`form::background_behind`) and half there, emitted after every control so it draws on
top, and switched by `set_visible` - the one call a `View` DOES honour. It is
reversible by construction. It was black once: over a control in a panel that
is a dark patch, not a control that faded. It follows that disabling a container greys its contents too,
which is what a classic RAD tool does.

# Examples

```
use crawrad_codegen::targets::makepad::components::needs_dim_overlay;

assert!(needs_dim_overlay("Label"));
// A Button greys itself: `button.rs` overrides `set_disabled` over an
// animator and `set_enabled` also stops the clicks, so a second layer
// would only double the effect.
assert!(!needs_dim_overlay("Button"));
```

Without the layer a disabled `Label` is drawn exactly like an enabled one
while already out of the focus chain and refusing its actions: it looks
alive and is dead. With it, `label1_dim` turns visible and the text reads
as unavailable.
