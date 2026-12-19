# State properties: enabled, visible, readonly

One form, 44 components, three buttons. Press a button and every
component that carries that property flips it at once. Whatever does not
change is a defect, named on sight.

This is the Makepad edition. The **egui** edition exists too, generated from
this very same `form_main.crawform`, and lives at
`examples/components/state-properties-egui`. The slint edition does not exist yet: that
target has no `readonly` at all (#68) and no ADR 0010 gate of its own (#69),
so an example there would only photograph a hole.

Each framework honours these three differently, and the only way to know which
is to look.

It doubles as a catalogue: one screen showing what every component in the
palette actually looks like.

## Run it

Open this folder in the IDE and press Run. Then press each button in turn and
watch all 44 at once.

## What each button does

| button | flips | on |
|---|---|---|
| Toggle enabled | `enabled` | 44 components |
| Toggle visible | `visible` | 43 components — every one but the Timer |
| Toggle readonly | `readonly` | 16 components |

The three command buttons are deliberately left out of every toggle: disabling
or hiding them would leave no way back.

## The checklist

A property is only worth testing where it makes sense. `readonly` on a Button
is not a defect waiting to be found — a Button holds no value to protect, and
`enabled` is the lever for it. So each cell carries one of four verdicts:

- **must** — the property applies here and the catalogue offers it. Pressing
  the button has to change something. This is what the example tests.
- `GAP` — the property applies here and the catalogue does **not** offer it.
- `noise` — the catalogue offers it where it does not apply.
- inert — offered and applicable, but the component draws nothing that could
  look different: no text to grey, no hover, no press.
- — — does not apply, and the catalogue correctly does not offer it.

The rule for `readonly` is the one that decides most of the table: **it applies
to a component that holds a value the user can change** — anything a dataset
could bind to a field. A command, a static graphic, a container, an indicator
and a navigation control hold no value, so `readonly` means nothing on them.

<!-- BEGIN GENERATED STATE_PROPERTIES_CHECKLIST — do not edit by hand; bless with CRAWRAD_BLESS_STATE_CHECKLIST=1 cargo test -p crawrad-doc state_properties_checklist -->
| component | class | enabled | visible | readonly |
|---|---|---|---|---|
| `badge1` | Badge | inert | **must** | — |
| `bevel1` | Bevel | inert | **must** | — |
| `bit_btn1` | BitBtn | **must** | **must** | — |
| `breadcrumb1` | Breadcrumb | **must** | **must** | — |
| `button4` | Button | **must** | **must** | — |
| `card1` | Card | **must** | **must** | — |
| `category_panel1` | CategoryPanel | **must** | **must** | — |
| `check_box1` | CheckBox | **must** | **must** | **must** |
| `check_list_box1` | CheckListBox | **must** | **must** | **must** |
| `chips1` | Chips | **must** | **must** | **must** |
| `color_box1` | ColorBox | **must** | **must** | **must** |
| `combo_box1` | ComboBox | **must** | **must** | **must** |
| `date_time_picker1` | DateTimePicker | **must** | **must** | **must** |
| `drawer1` | Drawer | **must** | **must** | — |
| `edit1` | Edit | **must** | **must** | **must** |
| `grid1` | Grid | **must** | **must** | **must** |
| `group_box1` | GroupBox | **must** | **must** | — |
| `image1` | Image | inert | **must** | — |
| `label1` | Label | **must** | **must** | — |
| `link_label1` | LinkLabel | **must** | **must** | — |
| `list_box1` | ListBox | **must** | **must** | — |
| `list_view1` | ListView | **must** | **must** | — |
| `mask_edit1` | MaskEdit | **must** | **must** | **must** |
| `memo1` | Memo | **must** | **must** | **must** |
| `multi_select1` | MultiSelect | **must** | **must** | **must** |
| `page_control1` | PageControl | **must** | **must** | — |
| `pagination1` | Pagination | **must** | **must** | — |
| `paint_box1` | PaintBox | inert | **must** | — |
| `panel1` | Panel | **must** | **must** | — |
| `progress_bar1` | ProgressBar | **must** | **must** | — |
| `radio_button1` | RadioButton | **must** | **must** | **must** |
| `radio_group1` | RadioGroup | **must** | **must** | **must** |
| `scroll_bar1` | ScrollBar | **must** | **must** | — |
| `scroll_box1` | ScrollBox | **must** | **must** | — |
| `shape1` | Shape | inert | **must** | — |
| `speed_button1` | SpeedButton | **must** | **must** | — |
| `spin_edit1` | SpinEdit | **must** | **must** | **must** |
| `splitter1` | Splitter | inert | **must** | — |
| `status_bar1` | StatusBar | **must** | **must** | — |
| `timer1` | Timer | **must** | — | — |
| `toggle1` | Toggle | **must** | **must** | **must** |
| `tool_bar1` | ToolBar | **must** | **must** | — |
| `track_bar1` | TrackBar | **must** | **must** | **must** |
| `tree_view1` | TreeView | **must** | **must** | — |
<!-- END GENERATED STATE_PROPERTIES_CHECKLIST -->

### What the table already says, before any click

`noise` appears **zero** times. The catalogue never offers `readonly` on a
button, never offers `visible` on a Timer. That side is right.

`GAP` appears **zero** times — it appeared **13** times when this example was
written, every one of them under `readonly`: `CheckBox`, `CheckListBox`,
`Chips`, `ColorBox`, `ComboBox`, `DateTimePicker`, `Grid`, `MultiSelect`,
`RadioButton`, `RadioGroup`, `SpinEdit`, `Toggle`, `TrackBar`. All thirteen
were closed; the list is kept because the example earned it by measuring it.

Each of those is a control a dataset would bind to a field, and each is
therefore a control that browse mode needs to lock without greying out. That
is the difference that makes `readonly` worth having at all: a disabled field
cannot be focused, read with the keyboard, or copied from; a read-only field
can do all three and only refuses the edit.

So `readonly` applies to 16 components here and the catalogue now offers it
on all 16. The checklist is the record of how that was found: it is measured
from the catalogue, not asserted, so it goes back to showing a gap the moment
a class gains a value the user can change and no way to refuse it.

## Why `enabled` and `readonly` are not the same lever

| | `enabled: false` | `readonly: true` |
|---|---|---|
| takes focus | no | yes |
| caret shown | no | yes |
| text selectable and copyable | no | yes |
| keyboard navigation reaches it | no | yes |
| accepts an edit | no | no |
| looks greyed | yes | usually not |

A form in browse mode that disables its fields tells the user the data is
unavailable. A form that marks them read-only tells the user the data is there
to be read and not yet open for change. Only the second is right, and only the
second lets the user select a value and copy it.
