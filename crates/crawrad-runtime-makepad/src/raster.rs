//! **The paths of a drawing, as pictures the screen shows**.
//!
//! Paths drawn one after the other are one picture, made again only when they, their
//! place in the pixels or the scale of the screen change.

use crawrad_runtime::painting::{PathDrawing, RasterBox, rasterize};
use makepad_widgets::*;

use crate::paint::Command;

/// The pictures of the paths of one box, kept from one frame to the next.
#[derive(Default)]
pub struct Rasters {
    /// The size of the box, in points: nothing of a path is drawn outside it.
    size: DVec2,
    kept: Vec<Kept>,
    /// How many of them this frame has used.
    used: usize,
}

struct Kept {
    drawings: Vec<PathDrawing>,
    place: RasterBox,
    /// Where the picture is, in pixels from the pixel of the corner; `None` when there is
    /// nothing to see.
    shown: Option<Rect>,
    texture: Option<Texture>,
}

/// How many commands from the first on are paths.
pub(crate) fn paths_together(commands: &[Command]) -> usize {
    commands
        .iter()
        .take_while(|c| matches!(c, Command::Path(_)))
        .count()
}

/// The box for `rasterize`, and the pixel its corner falls on.
pub(crate) fn place_of(origin: DVec2, size: DVec2, scale: f64) -> (RasterBox, DVec2) {
    let corner = origin * scale;
    let pixel = dvec2(corner.x.floor(), corner.y.floor());
    let place = RasterBox {
        size: (size.x as f32, size.y as f32),
        scale: scale as f32,
        corner: ((corner.x - pixel.x) as f32, (corner.y - pixel.y) as f32),
    };
    (place, pixel)
}

/// The pixels of a picture as Makepad keeps them: blue, green, red and alpha.
pub(crate) fn texels(pixels: &[u8]) -> Vec<u32> {
    pixels
        .chunks_exact(4)
        .map(|p| u32::from_be_bytes([p[3], p[0], p[1], p[2]]))
        .collect()
}

impl Rasters {
    /// Starts a frame of a box of this size.
    pub(crate) fn begin(&mut self, size: DVec2) {
        self.size = size;
        self.used = 0;
    }

    /// Ends the frame: what it did not use is let go.
    pub(crate) fn end(&mut self) {
        self.kept.truncate(self.used);
    }

    /// The picture of the paths of `commands`, and where it goes on the screen; `None`
    /// when nothing of them is seen.
    pub(crate) fn picture(
        &mut self,
        cx: &mut Cx,
        commands: &[Command],
        origin: DVec2,
        scale: f64,
    ) -> Option<(Texture, Rect)> {
        let (place, pixel) = place_of(origin, self.size, scale);
        let drawings: Vec<&PathDrawing> = commands
            .iter()
            .filter_map(|c| match c {
                Command::Path(drawing) => Some(drawing),
                _ => None,
            })
            .collect();
        let at = self.used;
        self.used += 1;
        let same = self.kept.get(at).is_some_and(|kept| {
            kept.place == place && kept.drawings.iter().eq(drawings.iter().copied())
        });
        if !same {
            let old = (at < self.kept.len()).then(|| self.kept.remove(at));
            let made = made(cx, drawings, place, old.and_then(|kept| kept.texture));
            self.kept.insert(at, made);
        }
        let kept = &self.kept[at];
        let shown = kept.shown?;
        let rect = Rect {
            pos: (pixel + shown.pos) / scale,
            size: shown.size / scale,
        };
        Some((kept.texture.clone()?, rect))
    }
}

fn made(
    cx: &mut Cx,
    drawings: Vec<&PathDrawing>,
    place: RasterBox,
    texture: Option<Texture>,
) -> Kept {
    let raster = rasterize(&drawings, place);
    let shown = raster.as_ref().map(|raster| Rect {
        pos: dvec2(raster.left as f64, raster.top as f64),
        size: dvec2(raster.width as f64, raster.height as f64),
    });
    let texture = match raster {
        None => texture,
        Some(raster) => {
            let format = TextureFormat::VecBGRAu8_32 {
                width: raster.width,
                height: raster.height,
                data: Some(texels(&raster.pixels)),
                updated: TextureUpdated::Full,
            };
            // The texture of the frame before is written over: a drawing that moves would
            // leave one behind sixty times a second
            match texture {
                Some(texture) => {
                    *texture.get_format(cx) = format;
                    Some(texture)
                }
                None => Some(Texture::new_with_format(cx, format)),
            }
        }
    };
    Kept {
        drawings: drawings.into_iter().cloned().collect(),
        place,
        shown,
        texture,
    }
}

#[cfg(test)]
#[path = "test/raster/test.rs"]
mod tests;
