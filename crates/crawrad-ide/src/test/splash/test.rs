//! End-to-end guards for the IDE's splash screen metadata and layout.
//!
//! `crawrad-splash` has its own crate version (`0.1.0`), distinct from the
//! shipped IDE binary's product version (`crawrad-ide`, `0.1.1`). These tests
//! verify that `crawrad-ide` hands its own `CARGO_PKG_VERSION` and workspace
//! metadata to the splash, that the splash actually renders them, and that both
//! fit unclipped at every supported splash size.

use crawrad_splash::{COLUMN, PHASES, Product, SUPPORTED_SIZES, ShaderCount, Steps, layout};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const MAIN_RS: &str = include_str!("../../main.rs");

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root two levels above crawrad-ide")
        .to_path_buf()
}

fn read_toml(path: &Path) -> toml::Value {
    let raw = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
    toml::from_str(&raw).unwrap_or_else(|e| panic!("failed to parse {}: {e}", path.display()))
}

#[test]
fn main_wires_ide_product_metadata_into_splash_open() {
    assert!(
        MAIN_RS.contains("crawrad_splash::open(\n        SPLASH_PRODUCT,")
            || MAIN_RS.contains("crawrad_splash::open(SPLASH_PRODUCT,"),
        "`main` must hand `SPLASH_PRODUCT` to `crawrad_splash::open`"
    );
    assert!(
        MAIN_RS.contains("version: env!(\"CARGO_PKG_VERSION\")"),
        "`SPLASH_PRODUCT.version` must come from `crawrad-ide`'s own `CARGO_PKG_VERSION`"
    );
    assert!(
        MAIN_RS.contains("authors: env!(\"CARGO_PKG_AUTHORS\")"),
        "`SPLASH_PRODUCT.authors` must come from workspace-inherited `CARGO_PKG_AUTHORS`"
    );
    assert!(
        MAIN_RS.contains("license: env!(\"CARGO_PKG_LICENSE\")"),
        "`SPLASH_PRODUCT.license` must come from workspace-inherited `CARGO_PKG_LICENSE`"
    );
}

#[test]
fn splash_renders_product_version_and_never_splash_crate_version() {
    let root = repo_root();
    let ide_manifest = read_toml(&root.join("crates/crawrad-ide/Cargo.toml"));
    let splash_manifest = read_toml(&root.join("crates/crawrad-splash/Cargo.toml"));

    let ide_version = ide_manifest["package"]["version"]
        .as_str()
        .expect("crawrad-ide package.version");
    let splash_version = splash_manifest["package"]["version"]
        .as_str()
        .expect("crawrad-splash package.version");

    assert_eq!(
        crate::SPLASH_PRODUCT.version,
        ide_version,
        "`SPLASH_PRODUCT.version` must equal `crawrad-ide`'s manifest version"
    );

    let frame = layout(
        &Steps::default(),
        ShaderCount::default(),
        crate::SPLASH_PRODUCT,
    );
    // The splash shows major.minor only (03/12/2026), so the title is compared
    // against the shortened product version, not the full one.
    let short = |v: &str| {
        let mut dots = v.char_indices().filter(|(_, c)| *c == '.');
        match (dots.next(), dots.next()) {
            (Some(_), Some((second, _))) => v[..second].to_string(),
            _ => v.to_string(),
        }
    };
    let title = &frame.texts[1];
    assert_eq!(
        title.text,
        format!("CrawRAD {}", short(ide_version)),
        "splash title must show the product version beside \"CrawRAD\""
    );
    assert_eq!(
        title.size, 70.0,
        "product version must share the main title font size"
    );
    assert_eq!(
        title.weight, 800,
        "product version must share the main title font weight"
    );

    // THIS GUARD IS NOW MOSTLY BLIND, ON PURPOSE, AND THE REASON MATTERS.
    //
    // It used to catch the splash showing its own crate version instead of the
    // product's, which was checkable because they differ (0.1.1 vs 0.1.0).
    // Since the splash shows major.minor only, BOTH shorten to "0.1" and the
    // screen can no longer tell them apart. It fires again the day the two
    // crates differ in major or minor, and until then it proves nothing.
    //
    // What carries that protection instead, and must not be deleted:
    //   - `crawrad-splash`'s `the_splash_crate_never_reads_its_own_package_version`,
    //     which refuses `CARGO_PKG_VERSION` anywhere in that crate's `lib.rs`;
    //   - the assertion above that `SPLASH_PRODUCT.version` comes from
    //     `crawrad-ide`'s own `CARGO_PKG_VERSION` and equals its manifest.
    if short(splash_version) != short(ide_version) {
        assert_ne!(
            title.text,
            format!("CrawRAD {}", short(splash_version)),
            "splash showed the `crawrad-splash` crate version ({splash_version}) instead of the product version ({ide_version})"
        );
    }

    // Even if both crates someday share a number, passing a distinct version
    // must change what `layout` renders (catches reading CARGO_PKG_VERSION in splash).
    let probe = Product {
        version: "99.88.77",
        ..crate::SPLASH_PRODUCT
    };
    let probe_frame = layout(&Steps::default(), ShaderCount::default(), probe);
    // Shown as major.minor, so the probe proves the CALLER's number reached the
    // layout -- 99.88 could not come from either crate's own version.
    assert_eq!(
        probe_frame.texts[1].text, "CrawRAD 99.88",
        "`crawrad-splash` ignored the caller-supplied version"
    );
}

#[test]
fn splash_footer_carries_workspace_authors_and_license() {
    let root = repo_root();
    let workspace = read_toml(&root.join("Cargo.toml"));
    let pkg = &workspace["workspace"]["package"];

    let authors: Vec<&str> = pkg["authors"]
        .as_array()
        .expect("workspace.package.authors array")
        .iter()
        .map(|v| v.as_str().expect("author string"))
        .collect();
    let license = pkg["license"]
        .as_str()
        .expect("workspace.package.license string");

    let frame = layout(
        &Steps::default(),
        ShaderCount::default(),
        crate::SPLASH_PRODUCT,
    );
    let footer = frame
        .texts
        .iter()
        .find(|t| t.text.contains("Copyright"))
        .expect("splash must render an English copyright footer line");

    for author in &authors {
        assert!(
            footer.text.contains(author),
            "footer {:?} is missing workspace author {:?}",
            footer.text,
            author
        );
    }
    assert!(
        footer.text.contains(license),
        "footer {:?} is missing workspace licence {:?}",
        footer.text,
        license
    );
}

#[test]
fn real_ide_splash_is_present_and_unclipped_at_every_supported_size() {
    let t0 = Instant::now();
    let mut steps = Steps::default();
    steps.begin(PHASES[0], t0);
    steps.begin(PHASES[1], t0 + Duration::from_millis(300));
    steps.begin(PHASES[2], t0 + Duration::from_millis(900));
    let frame = layout(
        &steps,
        ShaderCount {
            done: 47,
            total: 206,
            compiled: 47,
        },
        crate::SPLASH_PRODUCT,
    );

    // Major and minor only: the splash drops the patch (03/12/2026).
    let full = env!("CARGO_PKG_VERSION");
    let mut dots = full.char_indices().filter(|(_, c)| *c == '.');
    let shown = match (dots.next(), dots.next()) {
        (Some(_), Some((second, _))) => &full[..second],
        _ => full,
    };
    let expected_title = format!("CrawRAD {shown}");
    let title = frame
        .texts
        .iter()
        .find(|t| t.text == expected_title)
        .unwrap_or_else(|| panic!("expected title {expected_title:?} in splash frame"));
    let footer = frame
        .texts
        .iter()
        .find(|t| t.text.contains("Copyright"))
        .expect("expected copyright footer in splash frame");

    let bar_bottom = frame
        .fills
        .iter()
        .map(|f| f.area[3])
        .fold(0.0_f32, f32::max);

    for (w, h) in SUPPORTED_SIZES {
        for item in &frame.texts {
            assert!(
                item.area[0] >= 0.0
                    && item.area[1] >= 0.0
                    && item.area[0] < item.area[2]
                    && item.area[1] < item.area[3]
                    && item.area[2] <= w
                    && item.area[3] <= h,
                "text {:?} at {:?} overflows splash size ({w}, {h})",
                item.text,
                item.area
            );
        }

        let title_est_w = title.text.chars().count() as f32 * title.size * 0.56;
        assert!(
            title_est_w <= title.area[2] - title.area[0],
            "title {:?} estimated width {title_est_w:.1} clips box width {:.1}",
            title.text,
            title.area[2] - title.area[0]
        );
        assert!(title.area[3] <= 178.0, "title enters the mascot zone");

        assert!(
            footer.area[1] >= bar_bottom,
            "footer top {} overlaps progress bar bottom {bar_bottom}",
            footer.area[1]
        );
        assert!(
            footer.area[2] <= COLUMN,
            "footer right {} enters mascot column {COLUMN}",
            footer.area[2]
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
        let footer_est_w = footer.text.chars().count() as f32 * footer.size * 0.50;
        assert!(
            footer_est_w <= footer.area[2] - footer.area[0],
            "footer {:?} estimated width {footer_est_w:.1} clips box width {:.1}",
            footer.text,
            footer.area[2] - footer.area[0]
        );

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
