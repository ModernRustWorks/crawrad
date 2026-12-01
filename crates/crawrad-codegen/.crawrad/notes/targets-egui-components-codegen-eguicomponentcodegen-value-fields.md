---
kind: doc
id: targets-egui-components-codegen-eguicomponentcodegen-value-fields
---

The state fields that the USER changes by operating this control.

Not every field the body writes: only what the person edits. `ReadOnly` means
the person cannot change the value, so the generated body takes a copy of
these before drawing and puts it back afterwards when `readonly` is set.

Answered by the component, in its own file, because only the component knows
which of its fields is the value - and because a list in the middle is the
double maintenance point the class-dispatch gate refuses.

Empty by default: a control that holds no value the user can change has
nothing for `ReadOnly` to refuse, and the catalogue must not offer it one.

# Examples

```
use crawrad_codegen::targets::egui::components::value_fields;

assert_eq!(value_fields("CheckBox"), &["checked", "state"]);
// A Label shows a value; the user cannot change it.
assert!(value_fields("Label").is_empty());
```

Restoring after the fact rather than refusing up front is what egui's
immediate mode allows: the widget was already drawn from the old value this
frame, so putting it back means the next frame shows no change, and the
control still looks and feels completely normal - which is exactly what
`ReadOnly` is, and what separates it from `Enabled`.
