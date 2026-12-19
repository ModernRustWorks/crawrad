# State properties: enabled, visible, readonly

One form, 44 components, three buttons. Press a button and every component
that carries that property flips it at once. Whatever does not change is a
defect, named on sight.

This is the **Slint** edition. It is generated from **the same
`form_main.crawform`** as the Makepad and egui editions — not a comma was
changed in the form. That is the claim the example exists to test: one form,
all three targets.

It doubles as a catalogue: one screen showing what every component in the
palette actually looks like under Slint.

## Run it

Open this folder in the IDE and press Run, or build and launch it directly:

```sh
cargo run --manifest-path examples/components/state-properties-slint/Cargo.toml
```

Then press each button in turn and watch all 44 at once.

## The manifest is the scaffold's, on purpose

```toml
[dependencies]
slint = "=1.9.2"
crawrad-runtime = { path = "../../../../crates/crawrad-runtime" }
crawrad-runtime-slint = { path = "../../../../crates/crawrad-runtime-slint" }
```

Exactly what `dependencias_do_projeto(Slint, true, false)` declares and nothing
else, so this example is what the IDE's **New Project** actually writes.

## What differs from the Makepad and egui editions

The checklist of which property applies to which component lives in the
[Makepad README](../state-properties-makepad/README.md) and is **not
repeated here**: it is measured from the catalogue, and the catalogue is shared.
Copying it would make two tables that diverge at the first fix only one of
them receives.

What is not shared is **what each framework honours**. For Slint that is
tracked by `every_state_field_is_read_by_the_drawing_slint`
(`crates/crawrad-codegen/src/test/state_is_read/test.rs`), which watches the
ADR 0010 debt ratchet (`DIVIDA_SLINT`). Unlike egui (immediate mode), Slint is
retained mode: mutating a Rust state field only reaches the screen when
`sync_ui` pushes it to an `in-out property` bound in the `slint!` markup.

## Known findings exposed by this example

- **`visible`**: 42 of 43 visual components are bound and synced via
  `root.<field>_visible`. `Drawer` binds `root.drawer1_visible && (true && false)`
  because `opened` is baked as a literal `false` at generation time, so it stays
  hidden regardless of `visible`.
- **`enabled`**: 14 of 44 components are in `TAKES_ENABLED` and bound to
  `root.<field>_enabled` (`BitBtn`, `Button`, `CheckBox`, `ComboBox`, `Edit`,
  `LinkLabel`, `ListBox`, `MaskEdit`, `Memo`, `ScrollBar`, `SpeedButton`,
  `SpinEdit`, `Toggle`, `TrackBar`). The remaining 30 (24 **must** + 6 `inert`)
  are not bound at runtime because their Slint elements are containers/layouts
  (`Rectangle`, `HorizontalLayout`, `GroupBox`, `Text`, `Image`) or non-visual
  (`Timer`). Note also that `LinkLabel` disables clicks on its `TouchArea`
  without greying its text colour.
- **`readonly`**: Only 3 of 16 value-bearing components are in `TAKES_READONLY`
  (`Edit`, `MaskEdit`, `Memo`). The other 13 (`CheckBox`, `CheckListBox`,
  `Chips`, `ColorBox`, `ComboBox`, `DateTimePicker`, `Grid`, `MultiSelect`,
  `RadioButton`, `RadioGroup`, `SpinEdit`, `Toggle`, `TrackBar`) declare
  `pub readonly: bool` in Rust but never bind or check it in Slint markup or
  callbacks.
- **Generated clippy warnings**: `cargo clippy -- -D warnings` on this example
  currently fails on 9 lints inside generated `form_main.designer.rs`
  (`check_list_box.rs`, `multi_select.rs`, `splitter.rs`, `category_panel.rs`,
  `color_box.rs`).
