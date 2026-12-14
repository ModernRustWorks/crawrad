use super::{Product, ShaderCount, Steps, art};
use std::time::{Duration, Instant};

const SAMPLE_PRODUCT: Product = Product {
    version: "9.8.7",
    authors: "Isaque Pinheiro",
    license: "GPL-3.0-only",
    home: "",
};

#[test]
fn a_step_gets_its_time_when_the_next_one_begins() {
    let t0 = Instant::now();
    let mut steps = Steps::default();
    steps.begin("Starting the IDE", t0);
    assert_eq!(steps.list()[0].took, None);
    steps.begin("Preparing graphics", t0 + Duration::from_millis(400));
    assert_eq!(steps.list()[0].took, Some(Duration::from_millis(400)));
    assert_eq!(steps.list()[1].took, None);
}

#[test]
fn the_shader_counter_rides_on_the_running_step_until_it_is_done() {
    let mut steps = Steps::default();
    steps.begin("Preparing graphics", Instant::now());
    let none = ShaderCount::default();
    assert_eq!(steps.current_line(none), "Preparing graphics");
    let cold = ShaderCount {
        done: 47,
        total: 206,
        compiled: 47,
    };
    assert_eq!(steps.current_line(cold), "Preparing graphics  47 / 206");
    let warm = ShaderCount {
        done: 47,
        total: 206,
        compiled: 0,
    };
    assert_eq!(
        steps.current_line(warm),
        "Preparing graphics (cached)  47 / 206"
    );
    let over = ShaderCount {
        done: 206,
        total: 206,
        compiled: 206,
    };
    assert_eq!(steps.current_line(over), "Preparing graphics");
}

#[test]
fn the_bar_counts_finished_steps_and_the_shaders_of_the_running_one() {
    let t0 = Instant::now();
    let mut steps = Steps::default();
    steps.begin("a", t0);
    steps.begin("b", t0);
    let half = ShaderCount {
        done: 50,
        total: 100,
        compiled: 50,
    };
    assert!((steps.fraction(3, half) - 0.5).abs() < 1e-6);
    assert_eq!(
        steps.fraction(0, ShaderCount::default()),
        1.0,
        "never divides by zero"
    );
}

#[test]
fn the_picture_fills_the_window_and_keeps_its_colours() {
    let pixels = art::background(64, 40);
    assert_eq!(pixels.len(), 64 * 40);
    let red = |c: u32| c >> 16;
    assert!(
        red(pixels[0]) <= red(art::NIGHT) + 4,
        "the top left is night"
    );
    assert!(
        red(pixels[64 * 39]) > red(pixels[0]),
        "the bottom is warmer"
    );
    assert!(pixels.contains(&art::EMBER), "the mascot is drawn");
}

#[test]
fn the_phase_follows_the_counter_and_never_goes_back() {
    use super::phase;
    let none = ShaderCount::default();
    let half = ShaderCount {
        done: 3,
        total: 9,
        compiled: 3,
    };
    let all = ShaderCount {
        done: 9,
        total: 9,
        compiled: 9,
    };
    // With no shaders yet, the OPENING steps lead -- and they are the ones
    // the person watches for most of the wait (#221).
    super::opening_step(0);
    assert_eq!(phase(none, 0), 0);
    super::opening_step(2);
    assert_eq!(phase(none, 0), 2, "the opening steps have to show");
    // The long one: the UI framework's own start, which reports nothing
    // until the shaders begin. The bar used to sit on the step BEFORE it,
    // which had already finished in a tenth of a millisecond.
    super::opening_step(3);
    assert_eq!(phase(none, 0), 3, "the long wait has to be named");
    // The shaders take over the moment they exist.
    assert_eq!(phase(half, 0), 4);
    assert_eq!(phase(all, 1), 5);
    let later_batch = ShaderCount {
        done: 9,
        total: 12,
        compiled: 9,
    };
    assert_eq!(
        phase(later_batch, 5),
        5,
        "a later batch does not reopen the step"
    );
}

#[test]
fn the_layout_keeps_steps_and_bar_left_of_the_mascot() {
    let t0 = Instant::now();
    let mut steps = Steps::default();
    steps.begin("Starting the IDE", t0);
    steps.begin("Preparing graphics", t0 + Duration::from_millis(500));
    let frame = super::layout(
        &steps,
        ShaderCount {
            done: 10,
            total: 100,
            compiled: 10,
        },
        SAMPLE_PRODUCT,
    );
    let texts: Vec<&str> = frame.texts.iter().map(|t| t.text.as_str()).collect();
    assert!(texts.contains(&"Preparing graphics  10 / 100"));
    assert!(texts.contains(&"0.5 s"));
    assert!(frame.fills.iter().all(|f| f.area[2] <= super::COLUMN));
    assert!(
        frame
            .texts
            .iter()
            .skip(3)
            .all(|t| t.area[2] <= super::COLUMN)
    );
}

#[test]
fn the_title_shows_the_caller_version_beside_the_product_name_at_full_weight() {
    let steps = Steps::default();
    let frame = super::layout(&steps, ShaderCount::default(), SAMPLE_PRODUCT);
    let title = &frame.texts[1];
    // Major and minor only: the patch is dropped on the splash (03/12/2026).
    assert_eq!(title.text, "CrawRAD 9.8");
    assert_eq!(title.size, 70.0);
    assert_eq!(title.weight, 800);
    assert!(
        !title.text.contains(env!("CARGO_PKG_VERSION")),
        "the splash must render the caller's version, not its own crate version ({})",
        env!("CARGO_PKG_VERSION")
    );
}

#[test]
fn the_splash_crate_never_reads_its_own_package_version() {
    let lib_rs = include_str!("../lib.rs");
    assert!(
        !lib_rs.contains("CARGO_PKG_VERSION"),
        "`crawrad-splash` must never read its own CARGO_PKG_VERSION; the IDE binary must pass its version in"
    );
}

#[test]
fn the_footer_formats_authors_and_license_from_product_metadata() {
    let single = Product {
        version: "2.3.4",
        authors: "Ada Lovelace",
        license: "MIT",
        home: "",
    };
    assert_eq!(single.footer(), "Copyright © Ada Lovelace · MIT");

    let multiple = Product {
        version: "2.3.4",
        authors: "Ada Lovelace:Grace Hopper",
        license: "GPL-3.0-only",
        home: "",
    };
    assert_eq!(
        multiple.footer(),
        "Copyright © Ada Lovelace, Grace Hopper · GPL-3.0-only"
    );
}

#[test]
fn version_and_footer_are_present_and_unclipped_at_every_supported_size() {
    let t0 = Instant::now();
    let mut steps = Steps::default();
    steps.begin(super::PHASES[0], t0);
    steps.begin(super::PHASES[1], t0 + Duration::from_millis(300));
    steps.begin(super::PHASES[2], t0 + Duration::from_millis(900));
    let frame = super::layout(
        &steps,
        ShaderCount {
            done: 50,
            total: 206,
            compiled: 10,
        },
        SAMPLE_PRODUCT,
    );

    let title = frame
        .texts
        .iter()
        .find(|t| t.text.starts_with("CrawRAD "))
        .expect("title with product version must be present");
    // Major and minor only: the patch is dropped on the splash (03/12/2026).
    assert_eq!(title.text, "CrawRAD 9.8");
    assert_eq!(title.size, super::TITLE_SIZE);
    assert_eq!(title.weight, super::TITLE_WEIGHT);

    let footer = frame
        .texts
        .iter()
        .find(|t| t.text.contains("Copyright"))
        .expect("copyright and licence footer must be present");
    assert!(footer.text.contains(SAMPLE_PRODUCT.authors));
    assert!(footer.text.contains(SAMPLE_PRODUCT.license));

    let bar_bottom = frame
        .fills
        .iter()
        .map(|f| f.area[3])
        .fold(0.0_f32, f32::max);

    for (w, h) in super::SUPPORTED_SIZES {
        for fill in &frame.fills {
            assert!(
                fill.area[0] >= 0.0
                    && fill.area[1] >= 0.0
                    && fill.area[0] <= fill.area[2]
                    && fill.area[1] < fill.area[3]
                    && fill.area[2] <= w
                    && fill.area[3] <= h,
                "fill {:?} overflows supported size ({w}, {h})",
                fill.area
            );
        }
        for item in &frame.texts {
            assert!(
                item.area[0] >= 0.0
                    && item.area[1] >= 0.0
                    && item.area[0] < item.area[2]
                    && item.area[1] < item.area[3]
                    && item.area[2] <= w
                    && item.area[3] <= h,
                "text {:?} at {:?} overflows supported size ({w}, {h})",
                item.text,
                item.area
            );
        }

        // Title stays above the mascot and fits horizontally inside its box.
        assert!(title.area[3] <= 178.0);
        let title_est_w = title.text.chars().count() as f32 * title.size * super::TITLE_CHAR_EM;
        assert!(
            title_est_w <= title.area[2] - title.area[0],
            "title {:?} estimated width {title_est_w:.1} clips box width {:.1}",
            title.text,
            title.area[2] - title.area[0]
        );

        // Footer sits strictly below the progress bar, left of the mascot,
        // inside the window bottom, and fits both horizontally and vertically.
        assert!(
            footer.area[1] >= bar_bottom,
            "footer top {} overlaps progress bar bottom {bar_bottom}",
            footer.area[1]
        );
        assert!(
            footer.area[2] <= super::COLUMN,
            "footer right {} enters mascot column {}",
            footer.area[2],
            super::COLUMN
        );
        assert!(
            footer.area[3] <= h,
            "footer bottom {} clips window height {h}",
            footer.area[3]
        );
        assert!(
            footer.area[3] - footer.area[1] >= footer.size * 1.2,
            "footer box height {:.1} clips font size {}",
            footer.area[3] - footer.area[1],
            footer.size
        );
        let footer_est_w = footer.text.chars().count() as f32 * footer.size * super::FOOTER_CHAR_EM;
        assert!(
            footer_est_w <= footer.area[2] - footer.area[0],
            "footer {:?} estimated width {footer_est_w:.1} clips box width {:.1}",
            footer.text,
            footer.area[2] - footer.area[0]
        );

        // Verify integer pixel coordinates stay inside the scaled surface at
        // every standard Windows DPI scale factor.
        for scale in [1.0_f32, 1.25, 1.5, 1.75, 2.0] {
            let (pw, ph) = ((w * scale) as i32, (h * scale) as i32);
            for item in [title, footer] {
                let l = (item.area[0] * scale) as i32;
                let t = (item.area[1] * scale) as i32;
                let r = (item.area[2] * scale) as i32;
                let b = (item.area[3] * scale) as i32;
                assert!(
                    l >= 0 && t >= 0 && l < r && t < b && r <= pw && b <= ph,
                    "text {:?} clips at {scale}x DPI: rect=({l},{t},{r},{b}) window=({pw},{ph})",
                    item.text
                );
            }
        }
    }
}

#[test]
fn long_version_or_footer_scales_down_instead_of_clipping() {
    // Since 03/12/2026 the splash shows only major.minor, so `10.20.30-beta.1`
    // would be shortened to `10.20` and no longer exercise the rule. A version
    // string that is NOT `major.minor.patch` is passed through untouched, which
    // is how a long title can still reach the layout -- and it must scale down
    // rather than clip.
    let long = Product {
        version: "2026-12-03-nightly-abcdef0123456789",
        authors: "First Author:Second Author:Third Author",
        license: "GPL-3.0-only",
        home: "",
    };
    let frame = super::layout(&Steps::default(), ShaderCount::default(), long);
    let title = &frame.texts[1];
    let title_est_w = title.text.chars().count() as f32 * title.size * super::TITLE_CHAR_EM;
    assert!(title.size < super::TITLE_SIZE);
    assert!(title_est_w <= title.area[2] - title.area[0] + 0.01);

    let footer = frame
        .texts
        .iter()
        .find(|t| t.text.contains("Copyright"))
        .expect("footer present");
    let footer_est_w = footer.text.chars().count() as f32 * footer.size * super::FOOTER_CHAR_EM;
    assert!(footer.size < super::FOOTER_SIZE);
    assert!(footer_est_w <= footer.area[2] - footer.area[0] + 0.01);
}

#[test]
fn the_title_shows_only_major_and_minor() {
    // The patch number is noise on a welcome screen: it changes every release
    // and nobody reads a third number at that size. Asked for by the owner on
    // 03/12/2026, looking at the live splash showing "CrawRAD 0.1.1".
    let p = |v| Product {
        version: v,
        authors: "Isaque Pinheiro",
        license: "GPL-3.0-only",
        home: "",
    };
    assert_eq!(p("0.1.1").title(), "CrawRAD 0.1");
    assert_eq!(p("12.34.56").title(), "CrawRAD 12.34");
    // Already short, or not a three-part version: shown as it is, never mangled.
    assert_eq!(p("0.1").title(), "CrawRAD 0.1");
    assert_eq!(p("2").title(), "CrawRAD 2");
    assert_eq!(p("1.2.3-rc.4").title(), "CrawRAD 1.2");
    assert_eq!(p("  0.9.7  ").title(), "CrawRAD 0.9");
    assert_eq!(p("").title(), "CrawRAD");
}

/// **The footer stays readable with the home address on it.** `fitted_size`
/// shrinks a line that does not fit, silently: inside the step column's
/// 258 px the shipped footer came out at 5.9 px, which is present and
/// unreadable. The footer runs the width of the splash so it does not shrink
/// at all, and this says so in pixels rather than trusting the arithmetic.
#[test]
fn the_shipped_footer_is_not_shrunk_to_fit() {
    let shipped = Product {
        version: "0.1.4",
        authors: "Isaque Pinheiro",
        license: "GPL-3.0-only",
        home: "https://www.isaquepinheiro.com.br/crawrad",
    };
    let frame = super::layout(&Steps::default(), ShaderCount::default(), shipped);
    for line in [shipped.footer(), shipped.home_line()] {
        let drawn = frame
            .texts
            .iter()
            .find(|t| t.text == line)
            .unwrap_or_else(|| panic!("'{line}' is not drawn"));
        assert_eq!(
            drawn.size,
            super::FOOTER_SIZE,
            "'{line}' was fitted down to {} px: it does not fit the area it is given",
            drawn.size
        );
        // Left of the mascot, which fills the bottom right of the picture.
        assert!(
            drawn.area[2] <= super::COLUMN,
            "'{line}' runs into the mascot"
        );
    }
    assert_eq!(
        shipped.home_line(),
        "https://www.isaquepinheiro.com.br/crawrad"
    );
}

/// **The bar moves through the long step, and the line says what it is on.**
///
/// This is the defect the owner saw: the first three steps flashed past, the
/// fourth sat frozen for most of a minute with the bar at zero, and then the
/// IDE appeared without the bar ever filling. The shaders were the only
/// thing that could move it, and they begin AFTER that step (#228).
#[test]
fn a_step_that_says_what_it_is_doing_moves_the_bar_and_names_the_work() {
    let t0 = Instant::now();
    let mut steps = Steps::default();
    for (i, phase) in super::PHASES.iter().take(4).enumerate() {
        steps.begin(phase, t0 + Duration::from_millis(i as u64 * 10));
    }
    let quiet = ShaderCount::default();

    // Before: three finished of six, and nothing else could move it.
    assert_eq!(steps.filled(super::PHASES.len(), quiet, None), 0.5);
    assert_eq!(steps.running_line(quiet), "Loading the interface");

    // Saying how far moves it WITHIN the step.
    let half = steps.filled(super::PHASES.len(), quiet, Some((975, 1950)));
    assert!(
        half > 0.5 && half < 0.67,
        "the bar must advance inside the step, got {half}"
    );
    assert!(
        steps.filled(super::PHASES.len(), quiet, Some((1950, 1950))) > half,
        "further along must be further along"
    );
    // The name is not on the label's row any more: it ran under the counter.
    assert_eq!(steps.running_line(quiet), "Loading the interface");

    // A step that reports a total of zero is not a division by zero, and
    // must not pretend to be anywhere: it reads as the old behaviour.
    assert_eq!(steps.filled(super::PHASES.len(), quiet, Some((0, 0))), 0.5);
    // And the shaders still win once they start, which is what used to be
    // the only source of movement.
    let compiling = ShaderCount {
        done: 50,
        total: 100,
        compiled: 50,
    };
    assert_eq!(
        steps.filled(super::PHASES.len(), compiling, Some((0, 1950))),
        0.5833333
    );
}

/// **The name of the file being read never runs under the `at / of`
/// counter** (seen by the owner on the splash): it is drawn on its own line
/// under the running step, and the counter keeps its place at the right.
#[test]
fn the_thing_being_read_has_its_own_line_under_the_step() {
    let t0 = Instant::now();
    let mut steps = Steps::default();
    for (i, phase) in super::PHASES.iter().take(4).enumerate() {
        steps.begin(phase, t0 + Duration::from_millis(i as u64 * 10));
    }
    let long = "crates/crawrad-project/src/a/folder/deep/enough/to/overflow/notes_panel.rs";
    crawrad_os::progress::say(long, 975, 1950);
    let frame = super::layout(&steps, ShaderCount::default(), SAMPLE_PRODUCT);
    crawrad_os::progress::done();

    let find = |pred: &dyn Fn(&str) -> bool| frame.texts.iter().find(|t| pred(&t.text)).cloned();
    let label = find(&|t| t == "Loading the interface").expect("the step's label, alone");
    let count = find(&|t| t == "975 / 1950").expect("the counter");
    let name = find(&|t| t.ends_with("notes_panel.rs")).expect("the file being read");

    assert_eq!(
        count.area[1], label.area[1],
        "the counter stays on the step's row"
    );
    assert!(
        name.area[1] >= label.area[3],
        "the name is under the step, not on its row: {:?} vs {:?}",
        name.area,
        label.area
    );
    assert!(name.area[3] <= 360.0, "and above the bar: {:?}", name.area);
    assert!(name.area[2] <= super::COLUMN, "left of the mascot");
    assert!(
        name.text.starts_with('\u{2026}'),
        "too long: keeps the end, {}",
        name.text
    );
    assert!(
        name.text.chars().count() as f32 * super::DETAIL_SIZE * 0.5
            <= super::COLUMN - name.area[0] + 1.0,
        "the cut name fits its column: {}",
        name.text
    );
}
