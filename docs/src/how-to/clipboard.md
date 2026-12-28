# Copy and paste from your code

An Edit already copies and pastes by itself with the usual keys. To do it from
a button, a menu or any other handler, there is one call for each side.

## Copy

```rust
/// `btn_copy.on_click`
fn btn_copy_click(&mut self) {
    crawrad_runtime::clipboard::copy_text(&self.edt_total.text);
}
```

It takes the place of whatever was on the clipboard, and answers `false` when
the system refused.

## Paste

```rust
/// `btn_paste.on_click`
fn btn_paste_click(&mut self) {
    if let Some(text) = crawrad_runtime::clipboard::read_text() {
        self.edt_total.text = text;
    }
}
```

`None` means there is no text there: the clipboard is empty, or it holds a
picture or files.

## Where it works

On Windows, macOS and Linux. In the browser and on a phone the system does not
let a program ask, so `copy_text` answers `false` and `read_text` answers
`None`.
