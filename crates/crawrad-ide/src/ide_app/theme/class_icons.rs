use makepad_widgets::*;

live_design! {
    link crawrad_theme;
    use link::theme::*;
    use link::widgets::*;
    use link::shaders::*;
    use link::crawrad_theme::*;
    pub CrawradClassIcon = <View> {
        width: (CRAWRAD_ICONE_GRADE), height: (CRAWRAD_ICONE_GRADE),
        show_bg: true,
        draw_bg: {
            texture image: texture2d
            instance kind: -1.0 // none until the row sets one
            // **Greyed**, 0 or 1. The icon of a disabled button has to go
            // quiet with it: as TEXT it did that by itself, because the
            // button dimmed its own `draw_text`; as a drawing it is a
            // sibling, and nothing was telling it (#181, the owner's eye on
            // 07/12).
            instance disabled: 0.0
            // **The editor tab's rule** (#194): while a file is unsaved the
            // X gives its place to the orange dot, and comes back when the
            // mouse arrives. Both default to 0, so every other icon is
            // untouched: `mix(1.0, 0.0, 0.0)` is 1.0.
            instance dirty: 0.0
            instance hovered: 0.0
            uniform count: (CRAWRAD_ICONE_QUANTIDADE)
            uniform grade: (CRAWRAD_ICONE_GRADE)
            uniform cols: 16.0
            uniform color_off: (CRAWRAD_TEXTO_DESABILITADO)
            color: (CRAWRAD_TEXTO_TERCIARIO)

            fn pixel(self) -> vec4 {
                if self.kind < -0.5 {
                    return vec4(0.0, 0.0, 0.0, 0.0);
                }
                let u = min(self.rect_size.x, self.rect_size.y) / self.grade;
                let o = (self.rect_size - vec2(self.grade, self.grade) * u) * 0.5;
                let g = (self.pos * self.rect_size - o) / u;
                if g.x < 0.0 || g.y < 0.0 || g.x > self.grade || g.y > self.grade {
                    return vec4(0.0, 0.0, 0.0, 0.0);
                }
                let row = floor(self.kind / self.cols); // a grid: `icon_strip::STRIP_COLUMNS`
                let uv = vec2((self.kind - row * self.cols + g.x / self.grade) / self.cols, (row + g.y / self.grade) / ceil(self.count / self.cols));
                let a = sample2d(self.image, uv).x;
                let c = mix(self.color, self.color_off, self.disabled);
                let shown = a * mix(1.0, self.hovered, self.dirty);
                return vec4(c.rgb * c.a * shown, c.a * shown);
            }
        }
    }

    // **A chrome icon**: the same shader as a class icon, pointed at another
    // cell of the same strip (#181). The IDE's own buttons draw their icons
    // from the drawings in `crawrad_project::icons::Chrome`, never from a
    // font -- a role nobody drew does not compile, and nothing can go missing
    // on a machine where a font did not install.
    pub CrawradChromeIcon = <CrawradClassIcon> {
        draw_bg: { color: (CRAWRAD_TEXTO_SECUNDARIO) }
    }
}
