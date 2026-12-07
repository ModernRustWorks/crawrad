//! **The gates over the platform families a project declares** (#182).

use std::path::Path;

use crate::build_settings::TargetPlatform;
use crate::platforms::{
    PlatformFamily, families_of_member, is_multi_platform_member, manifest_block,
};

/// Writes a `Cargo.toml` carrying `block` and answers what the reader makes of it.
fn families_from(block: &str) -> Vec<PlatformFamily> {
    let dir = std::env::temp_dir().join(format!(
        "crawrad-platforms-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::create_dir_all(&dir);
    std::fs::write(
        dir.join("Cargo.toml"),
        format!("[package]\nname = \"p\"\nversion = \"0.1.0\"\n{block}"),
    )
    .expect("write the manifest");
    let out = families_of_member(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    out
}

/// **A project created by 0.1.4 keeps working.** The Web App template wrote
/// the single word `platform = "web"` long before this issue, and those
/// projects are on disk.
#[test]
fn the_single_word_a_web_app_already_writes_is_still_read() {
    assert_eq!(
        families_from("[package.metadata.crawrad]\nplatform = \"web\"\n"),
        vec![PlatformFamily::Web]
    );
}

/// The list is the shape a multi-platform project writes, and the order it
/// declares is the order the IDE will offer.
#[test]
fn the_list_is_read_in_the_order_it_was_written() {
    assert_eq!(
        families_from("[package.metadata.crawrad]\nplatforms = [\"desktop\", \"web\"]\n"),
        vec![PlatformFamily::Desktop, PlatformFamily::Web]
    );
    assert_eq!(
        families_from("[package.metadata.crawrad]\nplatforms = [\"web\", \"desktop\"]\n"),
        vec![PlatformFamily::Web, PlatformFamily::Desktop]
    );
}

/// Every other template says nothing, and every other template is a desktop
/// app. A project with no marker has to open as one.
#[test]
fn a_project_that_says_nothing_is_a_desktop_project() {
    assert_eq!(
        families_from(""),
        vec![PlatformFamily::Desktop],
        "a manifest with no crawrad block"
    );
    assert_eq!(
        families_of_member(Path::new("this-folder-does-not-exist")),
        vec![PlatformFamily::Desktop],
        "a folder with no manifest at all"
    );
}

/// **A word this IDE does not know is dropped, not guessed.** A project
/// written by a newer CrawRAD must not be silently read as something else --
/// but it still has to open, so what is left is the desktop.
#[test]
fn a_platform_this_version_does_not_know_is_dropped() {
    assert_eq!(
        families_from("[package.metadata.crawrad]\nplatforms = [\"desktop\", \"holodeck\"]\n"),
        vec![PlatformFamily::Desktop]
    );
    assert_eq!(
        families_from("[package.metadata.crawrad]\nplatforms = [\"holodeck\"]\n"),
        vec![PlatformFamily::Desktop],
        "nothing left means desktop, never an empty list"
    );
}

/// A family written twice is still one choice in the Run menu.
#[test]
fn the_same_family_twice_is_one_family() {
    assert_eq!(
        families_from("[package.metadata.crawrad]\nplatforms = [\"web\", \"web\"]\n"),
        vec![PlatformFamily::Web]
    );
}

/// Asking is what makes this type different, so the question has to be a
/// property of the project and not of the template that made it.
#[test]
fn only_more_than_one_family_makes_the_ide_ask() {
    let dir = std::env::temp_dir().join(format!("crawrad-platforms-ask-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    for (block, asks) in [
        (
            "[package.metadata.crawrad]\nplatforms = [\"desktop\"]\n",
            false,
        ),
        ("[package.metadata.crawrad]\nplatform = \"web\"\n", false),
        ("", false),
        (
            "[package.metadata.crawrad]\nplatforms = [\"desktop\", \"web\"]\n",
            true,
        ),
    ] {
        std::fs::write(
            dir.join("Cargo.toml"),
            format!("[package]\nname = \"p\"\nversion = \"0.1.0\"\n{block}"),
        )
        .expect("write the manifest");
        assert_eq!(
            is_multi_platform_member(&dir),
            asks,
            "wrong answer for:\n{block}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// What the generator writes has to be what the reader reads. This is the
/// round trip, and it is the only thing keeping the two from drifting.
#[test]
fn what_the_generator_writes_is_what_the_reader_reads() {
    for families in [
        vec![PlatformFamily::Desktop],
        vec![PlatformFamily::Web],
        vec![PlatformFamily::Desktop, PlatformFamily::Web],
        vec![
            PlatformFamily::Desktop,
            PlatformFamily::Web,
            PlatformFamily::Mobile,
        ],
    ] {
        assert_eq!(
            families_from(&manifest_block(&families)),
            families,
            "the block the generator writes did not read back"
        );
    }
}

/// A family covers targets, and every target belongs to exactly one family --
/// otherwise the Run question and the Build screen would disagree about what
/// the user picked.
#[test]
fn every_build_target_belongs_to_exactly_one_family() {
    for target in TargetPlatform::ALL {
        let owners: Vec<_> = PlatformFamily::ALL
            .iter()
            .filter(|f| f.targets().contains(target))
            .collect();
        assert_eq!(
            owners.len(),
            1,
            "{target:?} is claimed by {} families: {owners:?}",
            owners.len()
        );
        assert_eq!(
            PlatformFamily::of_target(*target),
            *owners[0],
            "{target:?}: `of_target` disagrees with `targets()`"
        );
    }
}

/// The key is persisted data: a project on disk names its platforms with
/// these words, so renaming one silently changes what an old project means.
#[test]
fn the_persisted_words_are_the_ones_on_disk() {
    assert_eq!(PlatformFamily::Desktop.key(), "desktop");
    assert_eq!(PlatformFamily::Web.key(), "web");
    assert_eq!(PlatformFamily::Mobile.key(), "mobile");
    for family in PlatformFamily::ALL {
        assert_eq!(PlatformFamily::from_key(family.key()), Some(*family));
    }
    assert_eq!(PlatformFamily::from_key("Desktop"), None, "case matters");
}

/// **The generated build script has to ask about the TARGET.**
///
/// Measured on 07/12/2026 (#182): with `#[cfg(target_os = "windows")]` -- which
/// in a build script describes the machine doing the building -- a generated
/// project compiled its Windows resource into a WebAssembly build and the link
/// died with `rust-lld: error: unknown file type: app.lib`. The project could
/// not leave Windows, and nothing explained why.
///
/// `gate_multi_platform_builds_both` proves the same thing by linking, and
/// takes minutes. This one takes microseconds and names the trap, so whoever
/// "simplifies" the guard back reads the reason here first.
#[test]
fn the_generated_build_script_asks_about_the_target_not_the_host() {
    let script = crate::project_template::APP_BUILD_RS;
    assert!(
        script.contains("CARGO_CFG_TARGET_OS"),
        "the generated build.rs no longer asks which target is being built:\n{script}"
    );
    assert!(
        !script.contains("cfg(target_os") && !script.contains("cfg!(target_os"),
        "the generated build.rs is guarded by `cfg(target_os ..)` again. In a \
         build script that is the HOST: on Windows it is always true, and a \
         WebAssembly or Linux build gets a Windows resource it cannot link.\n{script}"
    );
}
