//! **An Image draws its Picture**.
//!
//! The Makepad target emitted a blank `View` for an `Image`. Now the control
//! holds a makepad `<Image>` (`img`) and the sync hands it the picture's bytes
//! — PNG or JPEG, told apart by their signature —
//! through `ImageRef::load_png_from_data` / `load_jpg_from_data`
//! (`makepad-widgets-1.0.0/src/image.rs:433`, `:424`).
//!
//! Decoding is not cheap and the sync runs after every event (a mouse move is
//! one), so a [`Shown`] in the generated `App` remembers what is on screen and
//! the bytes are only decoded again when the picture changes.

use crawrad_note::note;
use makepad_widgets::*;

live_design! {
    link widgets;
    use link::widgets::*;
    use link::shaders::*;

    // An `<Image>` whose corners can be round
    pub CrawradPicture = <Image> {
        draw_bg: {
            instance corner_radius: 0.0
            fn pixel(self) -> vec4 {
                let color = mix(self.get_color(), #3, self.async_load);
                return Pal::premul(vec4(color.xyz, color.w * self.opacity))
                    * CrawradCorners::cover(self.pos * self.rect_size, self.rect_size, self.corner_radius);
            }
        }
    }
}

/// Rounds the corners of the picture shown by the `Image` at `path`.
pub fn round(cx: &mut Cx, ui: &WidgetRef, path: &[LiveId], radius: i64) {
    let radius = radius.max(0) as f64;
    ui.widget(path)
        .widget(id!(img))
        .apply_over(cx, live! { draw_bg: { corner_radius: (radius) } });
}

#[note("picture-shown")]
#[derive(Debug, Clone, Copy, Default)]
pub struct Shown {
    fingerprint: Option<u64>,
}

#[note("picture-frame-shown")]
#[derive(Default)]
pub struct FrameShown {
    version: Option<u64>,
    texture: Option<Texture>,
    size: (u32, u32),
}

#[note("picture-kind")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Png,
    Jpeg,
}

#[note("picture-kind-of")]
pub fn kind_of(bytes: &[u8]) -> Option<Kind> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        Some(Kind::Png)
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some(Kind::Jpeg)
    } else {
        None
    }
}

#[note("picture-fingerprint")]
pub fn fingerprint(bytes: &[u8]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    bytes.len().hash(&mut h);
    let step = (bytes.len() / 64).max(1);
    for b in bytes.iter().step_by(step).take(64) {
        b.hash(&mut h);
    }
    h.finish()
}

#[note("picture-show")]
pub fn show(cx: &mut Cx, ui: &WidgetRef, path: &[LiveId], bytes: &[u8], shown: &mut Shown) {
    let print = fingerprint(bytes);
    if shown.fingerprint == Some(print) {
        return;
    }
    shown.fingerprint = Some(print);
    let img = ui.widget(path).image(id!(img));
    let _ = match kind_of(bytes) {
        Some(Kind::Png) => img.load_png_from_data(cx, bytes),
        Some(Kind::Jpeg) => img.load_jpg_from_data(cx, bytes),
        None => Ok(()),
    };
    ui.widget(path).redraw(cx);
}

#[note("picture-show-frame")]
pub fn show_frame(
    cx: &mut Cx,
    ui: &WidgetRef,
    path: &[LiveId],
    frame: Option<(u32, u32, u64, &[u32])>,
    shown: &mut FrameShown,
    bytes_shown: &mut Shown,
) {
    let Some((w, h, version, pixels)) = frame else {
        if shown.version.is_some() {
            ui.widget(path).image(id!(img)).set_texture(cx, None);
            shown.version = None;
            shown.texture = None;
            shown.size = (0, 0);
            // Reset the bytes fingerprint so the static PNG/JPEG picture
            // re-uploads on the next sync after a live frame is cleared.
            *bytes_shown = Shown::default();
            ui.widget(path).redraw(cx);
        }
        return;
    };

    if shown.version == Some(version) {
        return;
    }

    let texture = match shown.texture.take() {
        Some(tex) if shown.size == (w, h) => tex,
        _ => Texture::new_with_format(
            cx,
            TextureFormat::VecBGRAu8_32 {
                width: w as usize,
                height: h as usize,
                data: None,
                updated: TextureUpdated::Empty,
            },
        ),
    };
    texture.put_back_vec_u32(cx, pixels.to_vec(), None);
    ui.widget(path)
        .image(id!(img))
        .set_texture(cx, Some(texture.clone()));
    shown.version = Some(version);
    shown.size = (w, h);
    shown.texture = Some(texture);
    ui.widget(path).redraw(cx);
}

#[cfg(test)]
#[path = "test/picture/test.rs"]
mod tests;
