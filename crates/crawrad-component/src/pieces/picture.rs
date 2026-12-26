// This file is EMITTED VERBATIM into the user's project by the code generator.
// It is the source the compiler reads, not a template.
//
// Rules that this imposes (enforced by the emitter gate):
// 1. no //! or #![...] outer attributes -- it is pasted into the middle of a file;
// 2. no dependency outside std -- the user did not ask for our crates;
// 3. no mention of our internal crates -- not even in comments;
// 4. every type must be public and every method must be documented in English;
// 5. no Portuguese anywhere in this file -- the user reads the code we emit.

/// Raw 32-bit BGRA pixel buffer for a live image frame.
///
/// Each `u32` is one pixel in `0xAARRGGBB` format (memory order `B, G, R, A` on
/// little-endian targets), stored in top-down row order with no row padding,
/// such that `bgra.len() == width as usize * height as usize`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Pixels {
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Pixel data in `0xAARRGGBB` order (`B, G, R, A` in memory), top-down, unpadded.
    pub bgra: Vec<u32>,
}

/// A graphic picture asset holding binary or vector data, or a live pixel frame.
///
/// Corresponds to the classic RAD `TPicture` / graphic holder.
#[derive(Clone, PartialEq, Eq, Hash, Default)]
pub struct Picture {
    /// Raw binary data of the graphic asset.
    pub bytes: Vec<u8>,
    /// Optional resource path or file source name.
    pub source: Option<String>,
    frame: Option<std::sync::Arc<Pixels>>,
    frame_version: u64,
}

impl Picture {
    /// Creates an empty picture holder.
    pub const fn empty() -> Self {
        Self {
            bytes: Vec::new(),
            source: None,
            frame: None,
            frame_version: 0,
        }
    }

    /// Creates a picture holder from raw encoded bytes and an optional source name.
    pub const fn new(bytes: Vec<u8>, source: Option<String>) -> Self {
        Self {
            bytes,
            source,
            frame: None,
            frame_version: 0,
        }
    }

    /// Attaches a source name to this picture.
    pub fn with_source(mut self, source: impl Into<String>) -> Self {
        self.source = Some(source.into());
        self
    }

    /// Whether this picture holds no graphic data.
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty() && self.frame.is_none()
    }

    /// Raw byte slice of the image.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Stores a live pixel frame and advances the frame version (wrapping).
    ///
    /// If `bgra.len() != width as usize * height as usize`, it stores nothing
    /// and does not panic.
    pub fn set_pixels(&mut self, width: u32, height: u32, bgra: Vec<u32>) {
        let Some(expected) = (width as usize).checked_mul(height as usize) else {
            return;
        };
        if bgra.len() != expected {
            return;
        }
        self.frame = Some(std::sync::Arc::new(Pixels {
            width,
            height,
            bgra,
        }));
        self.frame_version = self.frame_version.wrapping_add(1);
    }

    /// Drops any live pixel frame and advances the frame version (wrapping).
    pub fn clear_pixels(&mut self) {
        self.frame = None;
        self.frame_version = self.frame_version.wrapping_add(1);
    }

    /// Returns the live pixel frame as `(width, height, version, bgra)`, if any.
    pub fn frame(&self) -> Option<(u32, u32, u64, &[u32])> {
        self.frame
            .as_deref()
            .map(|p| (p.width, p.height, self.frame_version, p.bgra.as_slice()))
    }
}

impl std::fmt::Debug for Picture {
    /// Says which picture it is, not each of its bytes: how many, and their digest.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use std::hash::{Hash, Hasher};
        let mut digest = std::hash::DefaultHasher::new();
        self.bytes.hash(&mut digest);
        f.debug_struct("Picture")
            .field("source", &self.source)
            .field("bytes", &self.bytes.len())
            .field("digest", &digest.finish())
            .field("frame", &self.frame.as_ref().map(|p| (p.width, p.height)))
            .field("frame_version", &self.frame_version)
            .finish()
    }
}

impl std::fmt::Display for Picture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(frame) = &self.frame {
            write!(f, "(Pixels: {}x{})", frame.width, frame.height)
        } else if let Some(src) = &self.source {
            write!(f, "(Picture: {})", src)
        } else if self.is_empty() {
            write!(f, "(None)")
        } else {
            write!(f, "(Picture: {} bytes)", self.bytes.len())
        }
    }
}

impl std::str::FromStr for Picture {
    type Err = core::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();
        if trimmed.is_empty() || trimmed == "(None)" || trimmed == "(none)" {
            return Ok(Self::empty());
        }
        Ok(Self {
            bytes: Vec::new(),
            source: Some(trimmed.to_string()),
            frame: None,
            frame_version: 0,
        })
    }
}
