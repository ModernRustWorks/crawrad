---
kind: doc
id: targets-makepad-components-has-readonly-field
---

Whether this class carries `readonly` in its generated struct.

Read from the struct the class itself emits, never from a list in the middle,
so a class that gains or loses `Props::readonly` in the catalogue is picked
up with nothing else to edit. Same shape, and the same reason, as
`has_enabled_field`.

It exists because `ReadOnly` and `Enabled` share one seam in
`actions::generate_actions_dispatch`, and the seam has to know which of the
two guards a class can carry.

# Examples

```
use crawrad_codegen::targets::makepad::components::has_readonly_field;

assert!(has_readonly_field("Edit"));
// A Button holds no value, so there is nothing for ReadOnly to refuse.
assert!(!has_readonly_field("Button"));
```

`Edit`, `Memo` and `MaskEdit` answered true before anything else did. The
catalogue then gained the property for the controls that hold a value the
user can change and had no way to refuse it.
