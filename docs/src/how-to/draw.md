# Draw your own picture

A **PaintBox** shows what your code draws: a gauge, a map, a badge, a figure that moves.
What it draws on is a `Canvas`, and its names are the ones of the Canvas of a browser.

1. In the palette, open **Additional** and put a **PaintBox** on the form.
2. In the **Events** tab of the Object Inspector, double-click **OnPaint**.
3. Draw in the handler. `(0, 0)` is the top-left corner of the box:

```rust,ignore
pub fn paint_box1_paint(&mut self, canvas: &mut Canvas) {
    canvas.set_fill_style([30, 40, 60, 255]);
    canvas.fill_round_rect(0.0, 0.0, canvas.width(), canvas.height(), 12.0);
    canvas.set_fill_style([250, 200, 80, 255]);
    canvas.fill_circle(60.0, 60.0, 30.0);
}
```

A colour is red, green, blue and how much of it shows, from 0 to 255.

## Draw a shape of your own

`Path2d` keeps lines and curves. Fill it with `fill_path`, or draw only its line with
`stroke_path`:

```rust,ignore
let mut drop = Path2d::new();
drop.move_to(50.0, 10.0);
drop.bezier_curve_to(80.0, 50.0, 80.0, 90.0, 50.0, 90.0);
drop.bezier_curve_to(20.0, 90.0, 20.0, 50.0, 50.0, 10.0);
canvas.fill_path(&drop);
```

| To | Use |
|---|---|
| Go somewhere without drawing | `move_to` |
| Draw a straight line, or a curve | `line_to`, `quadratic_curve_to`, `bezier_curve_to` |
| Draw part of a circle | `arc`: angles in radians, clockwise, and 0 points to the right |
| Add a whole shape | `rect`, `round_rect`, `ellipse`, `Path2d::polygon` |
| Go back to the start | `close_path` |
| Move, turn or stretch it | `translated`, `rotated`, `scaled`: each gives another path |
| Cut a hole in it | `canvas.fill_path_with_holes`: a part inside another is a hole |

## Use a gradient

```rust,ignore
let sky = Gradient::linear(0.0, 0.0, 0.0, canvas.height())
    .stop(0.0, [20, 40, 90, 255])
    .stop(1.0, [250, 160, 90, 255]);
canvas.set_fill_gradient(sky);
canvas.fill_rect(0.0, 0.0, canvas.width(), canvas.height());
```

`Gradient::radial(x, y, r)` goes from a centre outwards. Every fill uses the gradient until
`set_fill_style` says a colour again; `set_stroke_gradient` does the same for lines. Text is
always in one colour.

## Change the line

`set_line_width` says how wide it is. For the line of a path, `set_line_cap` says how it
ends (`LineCap::Round`, `Butt` or `Square`) and `set_line_dash(&[8.0, 4.0], 0.0)` makes
dashes of 8 with spaces of 4. Change the last number a little each time, and they walk.

## Make it move

Put a **Timer** on the form, keep the time in a field, and change it in **OnTimer**. The box
is painted again when what it draws changes; a drawing that did not change costs nothing.

## When nothing is drawn

A path with no steps, outside the box, or with a number that is not one (a division by
zero, for example) draws nothing, and what comes after it is drawn as always. A gradient
with no `stop` has no colour, so it draws nothing too.
