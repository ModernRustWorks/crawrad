use super::*;

fn identity() -> Identity {
    Identity {
        app_id: "dev.crawrad.time_sheet".into(),
        title: "Ana's <time> & \"money\"".into(),
        version: "1.2.3".into(),
        permissions: vec!["CAMERA".into()],
        debuggable: false,
    }
}

/// A person is only asked for what the program said it needs, and another program cannot
/// look into the one that is handed on.
#[test]
fn the_package_says_whose_it_is_and_asks_for_no_more_than_it_needs() {
    let text = manifest(&identity());
    let has = |what: &str| assert!(text.contains(what), "{what} is not in\n{text}");
    has(r#"package="dev.crawrad.time_sheet""#);
    has(r#"android:versionCode="1002003" android:versionName="1.2.3""#);
    has(r#"android:label="Ana\'s &lt;time> &amp; &quot;money&quot;""#);
    has(r#"android:icon="@mipmap/icon""#);
    has(r#"android:debuggable="false""#);
    has("android.permission.INTERNET");
    has("android.permission.CAMERA");
    assert_eq!(text.matches("<uses-permission").count(), 3);
    assert!(!text.contains("LOCATION") && !text.contains("BLUETOOTH"));
}

#[test]
fn a_newer_version_has_a_greater_number() {
    let versions = ["0.0.0", "0.1.0", "0.1.1", "0.2.0", "1.0.0-beta.2", "1.10.0"];
    let codes = versions.map(version_code);
    assert!(codes.is_sorted_by(|a, b| a < b), "{codes:?}");
}

#[test]
fn a_title_is_never_read_as_the_name_of_something_else() {
    assert_eq!(label("@home"), "\\@home");
    assert_eq!(label("?"), "\\?");
    assert_eq!(label("C:\\"), "C:\\\\");
    assert_eq!(label("Folha de horas"), "Folha de horas");
}

#[test]
fn the_ground_of_the_icon_is_the_colour_of_its_edge() {
    let ground = |pixel: [u8; 4]| {
        let png = project_options::encode_png(256, 256, &pixel.repeat(256 * 256)).unwrap();
        let ico = project_options::ico_from_png(&png).unwrap();
        let [_, (_, colors), (_, picture)] = icon_files(&ico).unwrap();
        assert!(project_options::decode_png_to_rgba(&picture).is_ok());
        String::from_utf8(colors).unwrap()
    };
    assert!(ground([13, 148, 136, 255]).contains(">#0D9488<"));
    assert!(ground([13, 148, 136, 0]).contains(">#FFFFFF<"));
    assert!(icon_files(b"not an icon").is_err());
}

#[test]
fn the_permissions_come_from_the_project() {
    let project = std::env::temp_dir().join(format!("crawrad-permissions-{}", std::process::id()));
    std::fs::create_dir_all(&project).unwrap();
    let manifest = "[package]\nname = \"a\"\n\n[package.metadata.crawrad]\n\
                    android-permissions = [\"CAMERA\", \"not one\\\" />\"]\n";
    std::fs::write(project.join("Cargo.toml"), manifest).unwrap();
    let asked = permissions(&project);
    std::fs::remove_dir_all(&project).unwrap();
    assert_eq!(asked, ["CAMERA"]);
    assert!(permissions(&project).is_empty());
}
