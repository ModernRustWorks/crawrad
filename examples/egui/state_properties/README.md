# State properties: enabled, visible, readonly

One form, 44 components, three buttons. Press a button and every component
that carries that property flips it at once. Whatever does not change is a
defect, named on sight.

This is the **egui** edition. It is generated from **the same
`form_main.crawform`** as the Makepad edition — not a comma was changed in the
form. That is the claim the example exists to test: one form, more than one
framework.

It doubles as a catalogue: one screen showing what every component in the
palette actually looks like under egui.

## Run it

Open this folder in the IDE and press Run. Then press each button in turn and
watch all 44 at once.

## The manifest is the scaffold's, on purpose

```toml
[dependencies]
eframe = "0.36"
crawrad-runtime = { path = "../../../../crates/crawrad-runtime" }
```

Exactly what `dependencias_do_projeto(Egui, true, false)` declares and nothing
else, so this example is what the IDE's **New Project** actually writes. A
hand-tuned manifest is what hid #60 for as long as it hid: the project in that
report carried `eframe` alone, which the IDE never produces, and the bug was
read as the product's.

## What differs from the Makepad edition

The checklist of which property applies to which component lives in the
Makepad README and is **not repeated here**: it is measured from the
catalogue, and the catalogue is shared. Copying it would make two tables that
diverge at the first fix only one of them receives.

What is not shared is **what each framework honours**. For egui that is held
by its own gate, `every_state_field_is_read_by_the_drawing`, the unsuffixed one — it is egui that
`cobrar(&EGUI)` measures, while Makepad has its own suffixed twin
(`crates/crawrad-codegen/src/test/state_is_read/test.rs`): every state field a
component declares must be READ by the code that draws it, per ADR 0010. A
field the drawing ignores is a property the Object Inspector offers and the
screen never shows.

So the gate proves the generated code reads them. It does not prove the pixels
move — that is what this example is for, and what a person pressing the three
buttons sees.

## Known, and not this example's fault

- Several components draw as **empty boxes** (#64). The same set is empty in
  the Makepad edition, which is the useful part of knowing: a defect present
  on both targets is not in either runtime.
- `CategoryPanel` draws a stray `-` before its caption.
