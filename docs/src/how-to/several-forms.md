# Go from one form to another

A project can have several forms. The main form opens with the app; the others
are shown by your code, over the window or inside a part of it.

## Add the form

1. Select **File > New Form...**. The form opens in the Designer as `form_1`.
2. In the **Explorer**, right-click it and choose **Rename** to give it a name of
   its own (for example, `form_record`), then design it.
3. In the Rust file of the form that will open it, import the new form:

```rust,ignore
use crate::form_record_designer::FormRecord;
```

## Show it over the window

```rust,ignore
FormRecord::default().push();
```

On the desktop the form opens as a box in the middle of the window, and nothing
under it answers until it closes. On Android it slides in and fills the screen.

## Show it inside the main form

Use this for an app with a menu that stays and a screen that changes.

1. On the main form, add a **Panel** where the screens go, name it (for example,
   `pnl_page`), and set its **align** to `alClient` so that it takes the space left.
2. In the click of each menu button, show the form of that item:

```rust,ignore
fn btn_record_click(&mut self) {
    FormRecord::default().show_in("pnl_page");
}
```

The form fills the panel and follows its size, so **align** and **anchors** work
inside it. The next form shown in the same panel takes its place, and what was
typed in the first one is gone: keep what must survive outside the forms.

A form shown this way can call `show_in` too, with the name of a panel of the main
form, or `push()` to open a box over the whole window.

The panel's **OnShowForm** event runs each time another form is shown in it, from any
form: use it to mark the current item of the menu.

To have a screen from the start, call `show_in` in the main form's **OnCreate**.
