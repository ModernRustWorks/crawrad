//! The IDE's splash screen: what the IDE is doing while its own
//! window does not exist yet.
//!
//! The IDE's window waits for the GPU shaders, and on a first start that took
//! 13 s. The splash comes up in well under a second, on a thread of its
//! own, and follows the start on its own, from the shader counter the
//! vendored Makepad keeps (`makepad_platform::shader_progress`):
//!
//! 1. **Starting the IDE** — until the first shaders are asked for;
//! 2. **Preparing graphics `N / M`** — while they compile, "(cached)" when
//!    every one so far came from the disk cache;
//! 3. **Showing the window** — until the IDE's window is on the screen,
//!    which closes the splash.
//!
//! The IDE calls [`open`] once, at the top of `main`; nothing else. The look
//! is the mock-up the owner approved (25/10/2026). The window itself is
//! `crawrad_os::splash_window`, the only place with the `unsafe` it needs.
//!
//! # Platforms
//!
//! Everything in this crate is plain Rust and the same on every target: the
//! steps, the picture (computed, no image file) and where each line goes.
//! Only the window is per system, and today only Windows has one, where the
//! wait is long (DirectX's shader compiler keeps nothing between starts).
//! Linux (X11/Wayland) and macOS (AppKit) each need their own window in
//! `crawrad_os::splash_window`; until then `open` shows nothing there and the
//! IDE starts as before. The owner wants the idea on every system
//! (25/10/2026): measure the wait on Linux first, then the X11 window.

#![forbid(unsafe_code)]

mod art;

use crawrad_note::note;
use crawrad_os::splash_window::{Fill, Frame, Painter, Text};
use std::time::{Duration, Instant};

#[note("shadercount")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShaderCount {
    pub done: usize,
    pub total: usize,
    pub compiled: usize,
}

impl ShaderCount {
    fn from_tuple((done, total, compiled): (usize, usize, usize)) -> ShaderCount {
        ShaderCount {
            done,
            total,
            compiled,
        }
    }
}

#[note("phases")]
pub const PHASES: [&str; 6] = [
    "Starting the IDE",
    "Reading the components",
    "Preparing the palette",
    // **The long one**, and it was the one with no name. Measured on
    // 09/12/2026: the three steps above take under 3 ms TOGETHER -- 2.0 ms,
    // 0.6 ms and 0.1 ms -- and the bar then sat on "Preparing the palette"
    // for most of a minute, which is a step that had already finished. The
    // time goes into the UI framework's own start: the whole shell's DSL is
    // read and applied, the window is made, the fonts are loaded. None of
    // that reports anything, so the only honest thing the bar can do is say
    // what it is waiting for.
    "Loading the interface",
    "Preparing graphics",
    "Showing the window",
];

/// How far the IDE's own opening has got, before any graphics begin.
///
/// The splash used to report the SHADERS and nothing else, and the shaders
/// only start once Makepad does. Before that the IDE reads its component
/// catalogue and builds its palette, which on this machine was most of a
/// minute with the bar frozen at zero -- and a progress bar that cannot move
/// is worse than none: it states that something is being measured and then
/// contradicts itself. The owner and I both read it as a hang and killed the
/// process (#221).
///
/// An atomic and not a channel: the splash runs on its own thread and polls,
/// so this is one number written by one thread and read by another, which is
/// the smallest thing that can carry the fact.
static OPENING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// **Says which opening step has begun**, by its index in [`PHASES`].
#[note("opening-step")]
pub fn opening_step(step: usize) {
    OPENING.store(step, std::sync::atomic::Ordering::Relaxed);
}

/// What the last [`opening_step`] said.
#[note("opening")]
pub fn opening() -> usize {
    OPENING.load(std::sync::atomic::Ordering::Relaxed)
}

/// The phase to show, which never goes backwards.
///
/// The opening steps lead, and the shaders take over the moment they
/// exist: a count of zero means Makepad has not started compiling, not that
/// there is nothing to do.
#[note("phase")]
pub fn phase(shaders: ShaderCount, before: usize) -> usize {
    let now = if shaders.total == 0 {
        opening().min(PHASES.len() - 3)
    } else if shaders.done < shaders.total {
        PHASES.len() - 2
    } else {
        PHASES.len() - 1
    };
    now.max(before)
}

#[note("step")]
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub label: String,
    pub took: Option<Duration>,
}

#[note("steps")]
#[derive(Debug, Default)]
pub struct Steps {
    list: Vec<Step>,
    started: Option<Instant>,
}

impl Steps {
    #[note("steps-begin")]
    pub fn begin(&mut self, label: &str, now: Instant) {
        if let (Some(last), Some(started)) = (self.list.last_mut(), self.started) {
            last.took = Some(now - started);
        }
        self.list.push(Step {
            label: label.to_string(),
            took: None,
        });
        self.started = Some(now);
    }

    pub fn list(&self) -> &[Step] {
        &self.list
    }

    #[note("steps-current-line")]
    pub fn current_line(&self, shaders: ShaderCount) -> String {
        self.running_line(shaders)
    }

    /// **The running step's line**: its label, and the shader counter while
    /// the shaders compile.
    ///
    /// What the step is working on -- the file being read -- is NOT on this
    /// line: written after the label, a long name ran under the `at / of`
    /// counter at the right of the same row (seen by the owner on the
    /// splash). It has a line of its own under this one, see [`layout`].
    #[note("steps-running-line")]
    pub fn running_line(&self, shaders: ShaderCount) -> String {
        let Some(step) = self.list.last() else {
            return String::new();
        };
        if shaders.total == 0 || shaders.done >= shaders.total {
            return step.label.clone();
        }
        let source = if shaders.compiled == 0 {
            " (cached)"
        } else {
            ""
        };
        format!(
            "{}{source}  {} / {}",
            step.label, shaders.done, shaders.total
        )
    }

    #[note("steps-fraction")]
    pub fn fraction(&self, expected: usize, shaders: ShaderCount) -> f32 {
        self.filled(expected, shaders, None)
    }

    /// **How full the bar is**, counting the running step's own progress.
    ///
    /// The shaders were the only thing that could move it, and they begin
    /// AFTER the longest step: the bar stood still through the whole wait and
    /// then jumped. Any step that reports `done` out of `total` moves it now.
    #[note("steps-filled")]
    pub fn filled(
        &self,
        expected: usize,
        shaders: ShaderCount,
        within: Option<(usize, usize)>,
    ) -> f32 {
        let done = self.list.len().saturating_sub(1) as f32;
        let running = match (shaders.total, within) {
            (0, Some((at, of))) if of > 0 => at as f32 / of as f32,
            (0, _) => 0.0,
            (total, _) => shaders.done as f32 / total as f32,
        };
        ((done + running.clamp(0.0, 1.0)) / expected.max(1) as f32).clamp(0.0, 1.0)
    }
}

#[note("product")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Product {
    pub version: &'static str,
    pub authors: &'static str,
    pub license: &'static str,
    /// Where CrawRAD lives, from the manifest's `homepage`.
    pub home: &'static str,
}

/// The version as the splash shows it: major and minor only.
///
/// The patch number is noise on a welcome screen -- it changes with every
/// release and nobody reads a third number at that size. Anything that is not
/// `major.minor.patch` is passed through untouched rather than mangled, so a
/// pre-release or a hand-set string still shows what it says.
fn short_version(raw: &str) -> &str {
    let version = raw.trim();
    let mut parts = version.char_indices().filter(|(_, c)| *c == '.');
    match (parts.next(), parts.next()) {
        (Some(_), Some((second_dot, _))) => &version[..second_dot],
        _ => version,
    }
}

impl Product {
    pub fn title(&self) -> String {
        let version = short_version(self.version);
        if version.is_empty() {
            "CrawRAD".to_string()
        } else {
            format!("CrawRAD {version}")
        }
    }

    pub fn footer(&self) -> String {
        let authors = self
            .authors
            .split(':')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
        let license = self.license.trim();
        match (authors.is_empty(), license.is_empty()) {
            (false, false) => format!("Copyright © {authors} · {license}"),
            (false, true) => format!("Copyright © {authors}"),
            (true, false) => license.to_string(),
            (true, true) => String::new(),
        }
    }

    /// **Where CrawRAD lives**, on its own line under the copyright.
    ///
    /// Its own line because it is the one part of the footer a reader is meant
    /// to take away, and because both on one line do not fit the column.
    #[note("product-home-line")]
    pub fn home_line(&self) -> String {
        self.home.trim().to_string()
    }
}

#[note("size")]
pub const SIZE: (f32, f32) = (640.0, 400.0);
pub const SUPPORTED_SIZES: [(f32, f32); 1] = [SIZE];
const LEFT: f32 = 42.0;
#[note("column")]
pub const COLUMN: f32 = 300.0;
const ROW: f32 = 21.0;
const TITLE_AREA: [f32; 4] = [LEFT - 3.0, 66.0, 600.0, 146.0];
const TITLE_SIZE: f32 = 70.0;
const TITLE_WEIGHT: i32 = 800;
const FOOTER_AREA: [f32; 4] = [LEFT, 366.0, COLUMN, 380.0];
// The home address gets a line of its OWN, under the copyright. Both on one
// line is 88 characters, and `fitted_size` would have shrunk that to 5.9 px
// inside the column -- present, and unreadable. The column is where they both
// belong: the mascot fills the bottom right from x 327 at this height, so a
// footer run the width of the splash would be written over the drawing.
const HOME_AREA: [f32; 4] = [LEFT, 382.0, COLUMN, 396.0];
const FOOTER_SIZE: f32 = 11.0;
const FOOTER_WEIGHT: i32 = 400;
// Conservative em-width per character calibrated against Win32 GDI Segoe UI
// measurements (ExtraBold title 0.538 em/char, Regular footer 0.476 em/char).
const TITLE_CHAR_EM: f32 = 0.56;
const FOOTER_CHAR_EM: f32 = 0.50;
#[note("give-up")]
const GIVE_UP: Duration = Duration::from_secs(120);

fn fitted_size(text: &str, base: f32, max_width: f32, char_em: f32) -> f32 {
    let chars = text.chars().count() as f32;
    let estimated = chars * base * char_em;
    if estimated <= max_width || estimated <= 0.0 {
        base
    } else {
        base * (max_width / estimated)
    }
}

fn text(text: &str, area: [f32; 4], color: u32, size: f32, weight: i32) -> Text {
    Text {
        text: text.to_string(),
        area,
        color,
        size,
        weight,
        align_right: false,
    }
}

/// How big the name of the thing being worked on is drawn.
pub const DETAIL_SIZE: f32 = 11.0;

/// **The thing the running step is working on**, on a line of its own under
/// the step's label, so it never runs under the counter at the right.
///
/// The running step is always the last row, and between it and the bar there
/// is room for one small line. A name too long for the column keeps its END
/// -- the file name -- and loses its start, because the end is what changes
/// from one file to the next.
fn detail(what: &str, top: f32) -> Option<Text> {
    let what = what.trim();
    if what.is_empty() {
        return None;
    }
    let area = [LEFT + 16.0, top + ROW, COLUMN, top + ROW + 15.0];
    let room = ((area[2] - area[0]) / (DETAIL_SIZE * FOOTER_CHAR_EM)) as usize;
    let count = what.chars().count();
    let shown = match count > room {
        true => {
            let kept: String = what.chars().skip(count + 1 - room).collect();
            format!("\u{2026}{kept}")
        }
        false => what.to_string(),
    };
    Some(text(&shown, area, art::MUTED, DETAIL_SIZE, 400))
}

#[note("layout")]
pub fn layout(steps: &Steps, shaders: ShaderCount, product: Product) -> Frame {
    let mut frame = Frame::default();
    frame.texts.push(text(
        "Welcome to",
        [LEFT, 30.0, 600.0, 72.0],
        art::EMBER,
        33.0,
        600,
    ));
    let title = product.title();
    let title_size = fitted_size(
        &title,
        TITLE_SIZE,
        TITLE_AREA[2] - TITLE_AREA[0],
        TITLE_CHAR_EM,
    );
    frame
        .texts
        .push(text(&title, TITLE_AREA, art::INK, title_size, TITLE_WEIGHT));
    frame.texts.push(text(
        "VISUAL RAD FOR RUST",
        [LEFT, 146.0, 600.0, 168.0],
        art::MUTED,
        13.5,
        400,
    ));
    let lines = steps.list();
    let base = 322.0 - ROW * lines.len() as f32;
    for (i, step) in lines.iter().enumerate() {
        let top = base + ROW * i as f32;
        let running = step.took.is_none();
        frame.fills.push(Fill {
            area: [LEFT, top + 7.0, LEFT + 7.0, top + 14.0],
            color: if running { art::EMBER } else { art::OK },
        });
        let said = running.then(crawrad_os::progress::said).flatten();
        if let Some(line) = said.as_ref().and_then(|(what, _, _)| detail(what, top)) {
            frame.texts.push(line);
        }
        let (label, color) = if running {
            (steps.running_line(shaders), art::INK)
        } else {
            (step.label.clone(), art::MUTED)
        };
        frame.texts.push(text(
            &label,
            [LEFT + 16.0, top, COLUMN, top + ROW],
            color,
            13.5,
            400,
        ));
        // The running step shows how far it is where a finished one shows how
        // long it took: one column, never two numbers at once.
        if let Some((_, at, of)) = said.filter(|(_, _, of)| *of > 0) {
            let mut count = text(
                &format!("{at} / {of}"),
                [COLUMN - 80.0, top, COLUMN, top + ROW],
                art::MUTED,
                13.5,
                400,
            );
            count.align_right = true;
            frame.texts.push(count);
        }
        if let Some(took) = step.took {
            let mut secs = text(
                &format!("{:.1} s", took.as_secs_f32()),
                [COLUMN - 80.0, top, COLUMN, top + ROW],
                art::MUTED,
                13.5,
                400,
            );
            secs.align_right = true;
            frame.texts.push(secs);
        }
    }
    let within = crawrad_os::progress::said().map(|(_, at, of)| (at, of));
    let fraction = steps.filled(PHASES.len(), shaders, within);
    frame.fills.push(Fill {
        area: [LEFT, 360.0, COLUMN, 363.0],
        color: art::mix(art::NIGHT, art::INK, 0.18),
    });
    frame.fills.push(Fill {
        area: [LEFT, 360.0, LEFT + (COLUMN - LEFT) * fraction, 363.0],
        color: art::EMBER,
    });
    let footer = product.footer();
    if !footer.is_empty() {
        let footer_size = fitted_size(
            &footer,
            FOOTER_SIZE,
            FOOTER_AREA[2] - FOOTER_AREA[0],
            FOOTER_CHAR_EM,
        );
        frame.texts.push(text(
            &footer,
            FOOTER_AREA,
            art::mix(art::MUTED, art::INK, 0.5),
            footer_size,
            FOOTER_WEIGHT,
        ));
    }
    let home = product.home_line();
    if !home.is_empty() {
        let home_size = fitted_size(
            &home,
            FOOTER_SIZE,
            HOME_AREA[2] - HOME_AREA[0],
            FOOTER_CHAR_EM,
        );
        frame.texts.push(text(
            &home,
            HOME_AREA,
            art::mix(art::MUTED, art::INK, 0.3),
            home_size,
            FOOTER_WEIGHT,
        ));
    }
    frame
}

#[note("splash")]
struct Splash {
    product: Product,
    progress: fn() -> (usize, usize, usize),
    steps: Steps,
    phase: usize,
    opened: Instant,
}

impl Painter for Splash {
    fn size(&self) -> (f32, f32) {
        SIZE
    }

    fn picture(&self, width: usize, height: usize) -> Vec<u32> {
        art::background(width, height)
    }

    fn frame(&mut self, other_window_up: bool) -> Option<Frame> {
        if other_window_up || self.opened.elapsed() > GIVE_UP {
            return None;
        }
        let shaders = ShaderCount::from_tuple((self.progress)());
        let phase = phase(shaders, self.phase);
        while self.phase < phase {
            self.phase += 1;
            self.steps.begin(PHASES[self.phase], Instant::now());
        }
        Some(layout(&self.steps, shaders, self.product))
    }
}

#[note("open")]
pub fn open(product: Product, progress: fn() -> (usize, usize, usize)) {
    let mut steps = Steps::default();
    steps.begin(PHASES[0], Instant::now());
    crawrad_os::splash_window::spawn(Splash {
        product,
        progress,
        steps,
        phase: 0,
        opened: Instant::now(),
    });
}

#[cfg(test)]
#[path = "test/test.rs"]
mod test;
