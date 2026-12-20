# Components and the palette

Everything you place on a form is a **component**: a button, an edit box, a
grid, a data connection. The **palette** lists the components you can use, and
the **Object Inspector** shows the properties and events of the one you select.

## Visual and non-visual components

Most components are visible in the running app. Some are not — a data
connection, an action list, an image list. They still sit on the form at design
time, drawn as a small icon, so you can select them and set their properties.

## Live pixels on an `Image`

An `Image` can display a live BGRA pixel buffer (`0xAARRGGBB`, top-down,
`bgra.len() == width * height`) without encoding PNG or JPEG bytes each frame.
Call `set_pixels` from an event handler (such as a `Timer`'s `OnTimer`), and
call `clear_pixels` to return to the static `Picture` bytes:

```rust
/// `timer1.on_timer`
fn timer1_timer(&mut self) {
    let pixels = vec![0xFF20_80FF; 320 * 240];
    self.image1.picture.set_pixels(320, 240, pixels);
}
```

## Installing more components

A component can come as a **package**: a Rust crate with a `manifest.json` that
tells the IDE what it brings before anything is compiled.

- **Component ▸ Install Package…** installs a package from its folder.
- **Component ▸ Installed Packages…** shows what the palette loaded, and what
  it refused and why.

The IDE checks a package before it installs it. It refuses a package that
brings a component name already in use, or a property that would break the
forms that use it. You get the reason before waiting for a build.
