---
kind: doc
id: targets-makepad-components-visibility-wrapper
---

Whether this class needs a `<View>` wrapper to obey `visible`.

Makepad's `WidgetNode::set_visible` ships empty, and the leaf widgets these
classes adopt from it — `TextInput` for `Edit`, `Memo`, `MaskEdit` and
`DateTimePicker`, plus `RadioButton` and `SliderMinimal` — never override it.
So the generated `set_visible` call runs and does nothing, and the component
stays painted.

It fails by halves, which is worse than failing outright: the generated focus
table reads `visible && enabled`, so an invisible widget does leave the focus
chain and stop taking the caret while still being drawn. The control looks
alive and is dead, wearing the effect `enabled` was meant to produce.

`SpinEdit` has the same `TextInput` underneath and obeys `visible`, because it
already emits a `<View>` around it. A `View` implements `set_visible`. So each
class named here emits a `{name}_vis` wrapper that carries the geometry, the
leaf keeps the component's own id and fills the wrapper, and visibility is
driven on the wrapper. Keeping the id on the leaf is what leaves every other
call — text, events, `enabled`, tab order — pointing where it already did.

A class whose own widget implements `set_visible`, or that this target emits
as a `<View>` already, must not be listed here: it would gain a wrapper that
does nothing.

# Examples

```
use crawrad_codegen::targets::makepad::components::needs_visibility_wrapper;

assert!(needs_visibility_wrapper("Edit"));
assert!(!needs_visibility_wrapper("Button"));
```
