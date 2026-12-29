# Make a form follow its window

A form is designed at one size and used at many. Two things carry it from one to
the other: the `Anchors` of each control, and code, for what anchors cannot say.

## Hold the edges with Anchors

`Anchors` names the edges a control keeps its distance to. The edges are those of
what holds it: the form, or the panel it is in.

| Anchors | When the parent grows |
|---|---|
| left, top | stays where it is |
| left, top, right | gets wider |
| right, top | moves with the right edge |
| all four | fills the new room |

1. Select the control in the designer.
2. Open **Anchors** in the Object Inspector and turn the edges on or off.
3. Look at the result in other sizes with the sizes preview of the designer.

A button inside a panel follows the panel, so anchor the panel too.

## Move and size a control from code

In a Makepad app every visual control has `left`, `top`, `width` and `height`,
in the coordinates of what holds it. Read them to know where the control is and
write them to move it.

Anchors cannot split a room between two controls. Do it in the `OnResize` event of
the form:

```rust,ignore
/// `form_main.on_resize`
pub fn share_room(&mut self) {
    let each = (self.pnl_body.width - 16.0) / 2.0;
    self.memo_left.width = each;
    self.memo_right.left = each + 16.0;
    self.memo_right.width = each;
}
```

When `OnResize` runs, the anchors were already followed: `pnl_body.width` is the
new width. What your code writes has the last word, and the controls inside a
panel you resize follow it by their own anchors.

The buttons of a `ToolBar` are placed by the bar, and a `TabSheet` is always as
large as its `PageControl` lets it be.

## Open the window as it was left

Turn **RememberWindow** on in the main form of a Makepad app, and the program opens
where the window was, as big as it was, and maximized if it was closed that way. A
new project already comes with it on.

`Position` and `WindowState` say how the program opens the first time. From the
second on, what was remembered wins. A window left on a monitor that is no longer
there opens on one that is.

It is kept in `window.txt`, in the folder of the program: `%APPDATA%\<app>` on
Windows, `~/Library/Application Support/<app>` on macOS and `~/.config/<app>` on
Linux. Delete the file and the program opens as it was designed. On macOS and Linux
the system chooses the place of the window; the size and the maximize come back.
