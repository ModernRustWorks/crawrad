//! **The package of a program for Android**, with its own name, icon and version.
//!
//! What Makepad's packager leaves has the name of the crate, the picture of Android and
//! every permission there is. Its library, its fonts and its classes are taken from there
//! and put in a package that says whose it is, for Run and for Publish alike.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crawrad_os::process::CargoCall;

use crate::android_run::{
    MAKEPAD_PACKAGER_REV, android_sdk_dir, apk_path, app_id_for, explain_failure, packager_args,
    rust_triple, write_resource_markers,
};
use crate::background_card::STOPPED;
use crate::project_options;
use crate::rust_target::{install_watched, needs_install};
use crate::web_run::{PUBLISH_MARKER, Step, check_destination, clear_destination, metadata};

/// What nearly every phone and tablet of today has inside.
const PHONES: &str = "aarch64";
/// What a program may do without being given leave.
const ALWAYS: [&str; 2] = ["INTERNET", "ACCESS_NETWORK_STATE"];

/// Who the program is, for the phone.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Identity {
    app_id: String,
    title: String,
    version: String,
    /// The names Android gives them, `CAMERA`, besides those of [`ALWAYS`].
    permissions: Vec<String>,
    debuggable: bool,
}

/// Publishes `package` for phones: `<member>/dist-android/<package>-<version>.apk`.
///
/// # Errors
/// In the words of what failed, and when the folder has files no publish of ours wrote.
pub fn publish(
    root: &Path,
    member: &Path,
    package: &str,
    watch: &mut dyn FnMut(Step<'_>),
    stopped: &dyn Fn() -> bool,
) -> Result<PathBuf, String> {
    let dist = member.join("dist-android");
    check_destination(&dist)?;
    if let Some(triple) = rust_triple(PHONES).filter(|triple| needs_install(triple)) {
        stage(watch, "Installing", &format!("the {triple} target"));
        let pipe = crawrad_os::process::Pipe::Stderr;
        install_watched(triple, &mut |line| watch(Step::Cargo { pipe, line }))?;
    }
    let made = make(root, package, PHONES, true, watch, stopped)?;
    clear_destination(&dist)?;
    std::fs::create_dir_all(&dist).map_err(|e| format!("cannot make {}: {e}", dist.display()))?;
    write(
        &dist.join(PUBLISH_MARKER),
        b"crawrad android publish\n".as_slice(),
    )?;
    write(&dist.join(".gitignore"), b"*\n".as_slice())?;
    let name = format!("{package}-{}.apk", made.version);
    let into: PathBuf = dist.join(name).components().collect();
    std::fs::copy(&made.apk, &into).map_err(|e| format!("cannot write {}: {e}", into.display()))?;
    Ok(into)
}

/// A package that was made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Made {
    pub apk: PathBuf,
    pub version: String,
}

/// Builds `package` for the phones that have `abi`.
///
/// # Errors
/// In the words of what failed: the target, the build or the packager.
pub fn make(
    root: &Path,
    package: &str,
    abi: &str,
    release: bool,
    watch: &mut dyn FnMut(Step<'_>),
    stopped: &dyn Fn() -> bool,
) -> Result<Made, String> {
    let triple = rust_triple(abi).ok_or_else(|| format!("no Rust target triple for ABI {abi}"))?;
    let about = metadata(CargoCall::new(["metadata", "--format-version", "1"], root))?;
    let own = about.packages.iter().find(|one| one.name == package);
    let own = own.ok_or_else(|| format!("{package} is not in this workspace"))?;
    let member = own.manifest_path.parent().unwrap_or(root);

    stage(watch, "Preparing", "resources");
    write_resource_markers(root, triple, if release { "release" } else { "debug" })?;

    stage(watch, "Packaging", "the APK");
    let (sdk, app_id) = (android_sdk_dir(), app_id_for(package));
    // The packager exits 0 even when rustc fails, so success is the APK
    // existing -- and yesterday's APK must not pass for today's.
    let apk = apk_path(root, package);
    let _ = std::fs::remove_file(&apk);
    let mut command = crawrad_os::process::no_console("cargo");
    command
        .args(packager_args(abi, &sdk, &app_id, package, package, release))
        .env("CARGO_TERM_COLOR", "never")
        // the packager only looks for the library in the project's own `target`
        .env_remove("CARGO_TARGET_DIR")
        .env_remove("CARGO_BUILD_TARGET_DIR")
        .current_dir(root);
    let feed = |pipe, line: &str| watch(Step::Cargo { pipe, line });
    let built = crawrad_os::process::stream(&mut command, feed, stopped)?;
    if stopped() {
        return Err(STOPPED.into());
    }
    if !built.success || !apk.is_file() {
        let said = built.report();
        return Err(explain_failure(
            &said.unwrap_or_else(|| "android packaging failed".into()),
        ));
    }

    stage(watch, "Packaging", "its name and icon");
    let options = project_options::read(member);
    let identity = Identity {
        app_id,
        title: options.title,
        version: own.version.clone(),
        permissions: permissions(member),
        debuggable: !release,
    };
    let icon = project_options::current_icon(member, options.icon);
    Tools::found(&sdk)?.dress(&apk, &identity, &icon)?;
    Ok(Made {
        apk,
        version: identity.version,
    })
}

fn stage(watch: &mut dyn FnMut(Step<'_>), action: &str, what: &str) {
    watch(Step::Stage { action, what });
}

fn write(path: &Path, what: impl AsRef<[u8]>) -> Result<(), String> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)
            .map_err(|e| format!("cannot make {}: {e}", folder.display()))?;
    }
    std::fs::write(path, what).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// `android-permissions = ["CAMERA"]` in `[package.metadata.crawrad]`.
fn permissions(member: &Path) -> Vec<String> {
    let manifest = std::fs::read_to_string(member.join(crate::workspace::MANIFEST));
    let table = manifest
        .ok()
        .and_then(|text| text.parse::<toml::Table>().ok());
    let asked = table.as_ref().and_then(|t| {
        t.get("package")?
            .get("metadata")?
            .get("crawrad")?
            .get("android-permissions")?
            .as_array()
    });
    let names = asked.into_iter().flatten().filter_map(toml::Value::as_str);
    names
        .filter(|name| name.chars().all(|c| c.is_ascii_uppercase() || c == '_'))
        .map(str::to_string)
        .collect()
}

/// The number Android compares to know which version is newer: `1.2.3` is 1002003.
fn version_code(version: &str) -> u32 {
    let numbers = version.split(['-', '+']).next().unwrap_or_default();
    let mut parts = numbers.split('.').map(|n| n.parse::<u32>().unwrap_or(0));
    let mut next = |most: u32| parts.next().unwrap_or(0).min(most);
    let code = next(2000) * 1_000_000 + next(999) * 1000 + next(999);
    code.max(1)
}

fn quoted(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('"', "&quot;")
}

/// The words of the title as Android reads them: a `@` or a `?` at the start would be the
/// name of something else, and a `\` begins an escape.
fn label(title: &str) -> String {
    let text = quoted(&title.replace('\\', "\\\\").replace('\'', "\\'"));
    let escaped = text.starts_with(['@', '?']);
    format!("{}{text}", if escaped { "\\" } else { "" })
}

fn manifest(of: &Identity) -> String {
    let mut asked = String::new();
    for name in ALWAYS
        .into_iter()
        .chain(of.permissions.iter().map(String::as_str))
    {
        let _ = writeln!(
            asked,
            "    <uses-permission android:name=\"android.permission.{name}\" />"
        );
    }
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android"
    package="{app_id}" android:versionCode="{code}" android:versionName="{version}">
    <uses-sdk android:minSdkVersion="26" android:targetSdkVersion="33" />
    <uses-feature android:glEsVersion="0x00020000" android:required="true" />
{asked}    <application android:label="{title}" android:icon="@mipmap/icon"
        android:theme="@android:style/Theme.NoTitleBar.Fullscreen" android:allowBackup="true"
        android:supportsRtl="true" android:largeHeap="true" android:debuggable="{debuggable}">
        <meta-data android:name="android.max_aspect" android:value="2.1" />
        <activity android:name=".MakepadApp" android:exported="true"
            android:configChanges="orientation|screenSize|smallestScreenSize|screenLayout|keyboard|keyboardHidden|navigation|uiMode">
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>
    </application>
</manifest>
"#,
        app_id = of.app_id,
        code = version_code(&of.version),
        version = quoted(&of.version),
        title = label(&of.title),
        debuggable = of.debuggable,
    )
}

/// The phone cuts the icon in the shape it likes, so the picture goes whole inside, over a
/// ground: the colour of the picture's own edge, or white when it has no ground.
const ICON: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@color/icon_ground" />
    <foreground>
        <inset android:drawable="@mipmap/icon_picture" android:inset="22%" />
    </foreground>
</adaptive-icon>
"#;

/// The files of the icon, by their path in `res`.
fn icon_files(ico: &[u8]) -> Result<[(&'static str, Vec<u8>); 3], String> {
    let (w, h, rgba) =
        project_options::ico_frame_rgba(ico, 256).ok_or("the project's icon cannot be read")?;
    let top = 4 * (w as usize / 2);
    let ground = match rgba.get(top..top + 4) {
        Some([r, g, b, 255]) => format!("#{r:02X}{g:02X}{b:02X}"),
        _ => "#FFFFFF".to_string(),
    };
    let colors = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources>\n    \
         <color name=\"icon_ground\">{ground}</color>\n</resources>\n"
    );
    Ok([
        ("mipmap-anydpi-v26/icon.xml", ICON.into()),
        ("values/colors.xml", colors.into_bytes()),
        (
            "mipmap-xxxhdpi/icon_picture.png",
            project_options::encode_png(w, h, &rgba)?,
        ),
    ])
}

/// The programs of the Android SDK that make a package.
struct Tools {
    /// `aapt`, `zipalign` and `apksigner` are in it.
    build_tools: PathBuf,
    android_jar: PathBuf,
    java_home: PathBuf,
    keystore: PathBuf,
}

/// The first folder in `of` that has `file`.
fn folder_with(of: &Path, file: &str) -> Option<PathBuf> {
    let mut folders: Vec<PathBuf> = std::fs::read_dir(of)
        .ok()?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|folder| folder.join(file).is_file())
        .collect();
    folders.sort();
    folders.pop()
}

fn cargo_home() -> Option<PathBuf> {
    let given = std::env::var_os("CARGO_HOME").map(PathBuf::from);
    let home = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    given.or_else(|| Some(PathBuf::from(std::env::var_os(home)?).join(".cargo")))
}

/// The key of the packager, which is the one of what was already on the phone: with
/// another, Android would refuse the new version of the program.
fn keystore() -> Option<PathBuf> {
    let checkouts = cargo_home()?.join("git").join("checkouts");
    let short = &MAKEPAD_PACKAGER_REV[..7];
    let key = format!("{short}/tools/cargo_makepad/debug.keystore");
    folder_with(&checkouts, &key).map(|folder| folder.join(key))
}

impl Tools {
    fn found(sdk: &Path) -> Result<Self, String> {
        let missing = |what: &str| {
            format!("{what} was not found: run Check Environment to install the Android tools")
        };
        let aapt = format!("aapt{}", std::env::consts::EXE_SUFFIX);
        Ok(Self {
            build_tools: folder_with(&sdk.join("build-tools"), &aapt)
                .ok_or_else(|| missing("aapt"))?,
            android_jar: folder_with(&sdk.join("platforms"), "android.jar")
                .ok_or_else(|| missing("android.jar"))?
                .join("android.jar"),
            java_home: sdk.join("openjdk"),
            keystore: keystore().ok_or_else(|| missing("the key of the Android packager"))?,
        })
    }

    fn run(&self, program: &Path, args: &[&std::ffi::OsStr]) -> Result<(), String> {
        let mut command = crawrad_os::process::no_console(program);
        command.args(args).env("JAVA_HOME", &self.java_home);
        let out = crawrad_os::process::wait(&mut command)?;
        if out.success {
            return Ok(());
        }
        let name = program.file_stem().unwrap_or_default().to_string_lossy();
        Err(out.report().unwrap_or_else(|| format!("{name} failed")))
    }

    /// Makes `apk` again from the pieces the packager left beside it.
    fn dress(&self, apk: &Path, of: &Identity, ico: &[u8]) -> Result<(), String> {
        let left = apk.parent().ok_or("the APK has no folder")?;
        let work = left.with_file_name("crawrad");
        let _ = std::fs::remove_dir_all(&work);
        let (inside, res) = (work.join("inside"), work.join("res"));
        std::fs::create_dir_all(&inside)
            .map_err(|e| format!("cannot make {}: {e}", inside.display()))?;
        for piece in ["classes.dex", "lib", "assets"] {
            std::fs::rename(left.join(piece), inside.join(piece))
                .map_err(|e| format!("the packager left no {piece}: {e}"))?;
        }
        for (path, bytes) in icon_files(ico)? {
            write(&res.join(path), bytes)?;
        }
        let about = work.join("AndroidManifest.xml");
        write(&about, manifest(of))?;

        let (loose, aligned) = (work.join("loose.apk"), work.join("aligned.apk"));
        let exe = |name: &str| format!("{name}{}", std::env::consts::EXE_SUFFIX);
        self.run(
            &self.build_tools.join(exe("aapt")),
            &[
                "package".as_ref(),
                "-f".as_ref(),
                "-F".as_ref(),
                loose.as_ref(),
                "-I".as_ref(),
                self.android_jar.as_ref(),
                "-M".as_ref(),
                about.as_ref(),
                "-S".as_ref(),
                res.as_ref(),
                inside.as_ref(),
            ],
        )?;
        self.run(
            &self.build_tools.join(exe("zipalign")),
            &[
                "-f".as_ref(),
                "4".as_ref(),
                loose.as_ref(),
                aligned.as_ref(),
            ],
        )?;
        self.run(
            &self.java_home.join("bin").join(exe("java")),
            &[
                "-jar".as_ref(),
                self.build_tools.join("lib").join("apksigner.jar").as_ref(),
                "sign".as_ref(),
                "--ks".as_ref(),
                self.keystore.as_ref(),
                "--ks-key-alias".as_ref(),
                "androiddebugkey".as_ref(),
                "--ks-pass".as_ref(),
                "pass:android".as_ref(),
                aligned.as_ref(),
            ],
        )?;
        std::fs::copy(&aligned, apk).map_err(|e| format!("cannot write {}: {e}", apk.display()))?;
        let _ = std::fs::remove_dir_all(&work);
        Ok(())
    }
}

#[cfg(test)]
#[path = "test/android_package/test.rs"]
mod test;
