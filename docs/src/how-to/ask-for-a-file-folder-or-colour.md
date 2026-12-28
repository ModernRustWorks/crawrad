# Ask for a file, a folder or a colour

The Toolbox has a component for each question: `OpenDialog`, `SaveDialog`,
`FolderDialog` and `ColorDialog`. Drop one on the form. It does not show in the
running program until your code calls `execute`.

## A folder

```rust
/// `btn_folder.on_click`
fn btn_folder_click(&mut self) {
    if self.dlg_folder1.execute() {
        self.lbl_folder.text = self.dlg_folder1.folder.clone();
    }
}
```

The system's own window opens, and `execute` answers `true` when a folder was
chosen. `OpenDialog` and `SaveDialog` work the same way, with `file_name`.

## A colour

The colour window belongs to the program, so `execute` returns at once and the
answer comes in `OnClose`:

```rust
/// `btn_color.on_click`
fn btn_color_click(&mut self) {
    self.dlg_color1.execute();
}

/// `dlg_color1.on_close`
fn dlg_color1_close(&mut self) {
    if self.dlg_color1.modal_result == ModalResult::Ok {
        self.lbl_color.font.color = self.dlg_color1.color.into();
    }
}
```

The window opens on the component's `Color`, and Cancel leaves it as it was.

## With nobody at the screen

A test or an agent answers through the environment, before the program starts:

| Variable | What it holds |
|---|---|
| `CRAWRAD_FILE_DIALOG_ANSWER` | The path for the file and folder windows; empty is Cancel |
| `CRAWRAD_COLOR_DIALOG_ANSWER` | The colour as `#RRGGBB`; empty is Cancel |
