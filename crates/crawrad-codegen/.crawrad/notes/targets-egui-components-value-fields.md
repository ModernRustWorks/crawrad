---
kind: doc
id: targets-egui-components-value-fields
---

The state fields a person changes by operating this class, asked of the
component itself.

A thin accessor over `EguiComponentCodegen::value_fields`, so callers do not
have to resolve the component first, and so no list of classes grows here.
Empty for a class the registry does not know, and for every control that
holds no value the user can change.

# Examples

```
use crawrad_codegen::targets::egui::components::value_fields;

assert_eq!(value_fields("CheckBox"), &["checked", "state"]);
assert!(value_fields("Label").is_empty());
```
