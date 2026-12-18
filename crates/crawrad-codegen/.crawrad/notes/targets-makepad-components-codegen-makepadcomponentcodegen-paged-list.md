---
kind: doc
id: targets-makepad-components-codegen-makepadcomponentcodegen-paged-list
---

The list widget a linked `Pagination` drives, and the `use` it needs.

The first value is the `WidgetRef` accessor; the second, the `use` line of its
extension when the form does not import it already.

Answered by the list, never by the Pagination: a Pagination that named the
classes it can drive would be a dispatcher hidden in a component file, the
defect the class-dispatch gate refuses. `None` by default: only a component
the registry marks as providing `PAGINATION_LIST` answers.

The widget must offer `set_load_more(cx, bool)` and `reached_end(actions)`.
