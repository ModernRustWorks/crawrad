//! Android application packaging, deployment, and log streaming.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{JoinHandle, spawn};
use std::time::{Duration, Instant};

use crate::rust_target::TargetGate;

/// The Makepad 1.0 commit pinned for `cargo-makepad` packaging.
///
/// Newer or older revisions of `cargo-makepad` expect different resource paths
/// and AndroidManifest templates; pinning this commit keeps packaging repeatable.
///
/// # Examples
///
/// ```rust
/// use crawrad_project::android_run::MAKEPAD_PACKAGER_REV;
///
/// assert_eq!(MAKEPAD_PACKAGER_REV.len(), 40);
/// ```
pub const MAKEPAD_PACKAGER_REV: &str = "a1868e19d3bb955200957efb3c880791a43424eb";

const LOG_CAPACITY: usize = 2000;

/// An Android device or emulator reported by `adb devices -l`.
///
/// # Examples
///
/// ```rust
/// use crawrad_project::android_run::Device;
///
/// let dev = Device {
///     serial: "emulator-5554".to_string(),
///     state: "device".to_string(),
///     model: "Pixel 7".to_string(),
///     emulator: true,
/// };
/// assert!(dev.emulator);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    /// The `adb` device serial (e.g. `emulator-5554` or a USB serial).
    pub serial: String,
    /// The connection state column from `adb devices -l` (e.g. `device` or `unauthorized`).
    pub state: String,
    /// The human-readable device model with underscores replaced by spaces.
    pub model: String,
    /// Whether `serial` identifies a local Android emulator (`emulator-...`).
    pub emulator: bool,
}

/// One Android toolchain or emulator prerequisite for [`setup_status`].
///
/// # Examples
///
/// ```rust
/// use crawrad_project::android_run::SetupItem;
///
/// let item = SetupItem {
///     key: "sdk",
///     label: "Android SDK, NDK and Java 17",
///     size: "1.3 GB",
///     installed: false,
///     optional: false,
/// };
/// assert_eq!(item.key, "sdk");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetupItem {
    /// Stable machine identifier (`rust_targets`, `packager`, `sdk`, `emulator`).
    pub key: &'static str,
    /// Human-readable label shown in setup status output.
    pub label: &'static str,
    /// Approximate download/disk footprint shown to the user.
    pub size: &'static str,
    /// Whether this prerequisite is currently present on disk.
    pub installed: bool,
    /// Whether the item is optional (e.g. local emulator when using a physical phone).
    pub optional: bool,
}

/// Returns the single CrawRAD-managed Android SDK directory.
///
/// Keeping SDK, NDK, and OpenJDK in one CrawRAD-owned folder avoids colliding
/// with an existing Android Studio installation while remaining easy to locate.
///
/// # Examples
///
/// ```rust
/// use crawrad_project::android_run::android_sdk_dir;
///
/// let sdk = android_sdk_dir();
/// assert!(sdk.ends_with("android-sdk"));
/// ```
pub fn android_sdk_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            return PathBuf::from(local).join("CrawRAD").join("android-sdk");
        }
        if let Some(profile) = std::env::var_os("USERPROFILE") {
            return PathBuf::from(profile)
                .join("AppData")
                .join("Local")
                .join("CrawRAD")
                .join("android-sdk");
        }
        PathBuf::from("CrawRAD").join("android-sdk")
    }
    #[cfg(not(windows))]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("CrawRAD")
                .join("android-sdk");
        }
        PathBuf::from(".local")
            .join("share")
            .join("CrawRAD")
            .join("android-sdk")
    }
}

fn exe_name(base: &str) -> String {
    if cfg!(windows) {
        format!("{base}.exe")
    } else {
        base.to_string()
    }
}

fn system_sdk_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for var in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
        if let Some(val) = std::env::var_os(var)
            && !val.is_empty()
        {
            roots.push(PathBuf::from(val));
        }
    }
    #[cfg(windows)]
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        roots.push(PathBuf::from(local).join("Android").join("Sdk"));
    }
    roots
}

fn adb_bin() -> PathBuf {
    let name = exe_name("adb");
    let crawrad_adb = android_sdk_dir().join("platform-tools").join(&name);
    if crawrad_adb.is_file() {
        return crawrad_adb;
    }
    for root in system_sdk_roots() {
        let candidate = root.join("platform-tools").join(&name);
        if candidate.is_file() {
            return candidate;
        }
    }
    PathBuf::from(name)
}

fn emulator_bin() -> Option<PathBuf> {
    let name = exe_name("emulator");
    for root in system_sdk_roots() {
        let candidate = root.join("emulator").join(&name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Parses `adb devices -l` output into [`Device`] entries.
///
/// # Examples
///
/// ```rust
/// use crawrad_project::android_run::parse_devices;
///
/// let raw = "List of devices attached\nemulator-5554 device model:Pixel_7\n";
/// let devs = parse_devices(raw);
/// assert_eq!(devs.len(), 1);
/// assert_eq!(devs[0].model, "Pixel 7");
/// assert!(devs[0].emulator);
/// ```
pub fn parse_devices(adb_devices_l: &str) -> Vec<Device> {
    let mut out = Vec::new();
    for line in adb_devices_l.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("List of devices") || trimmed.starts_with('*')
        {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(serial) = parts.next() else {
            continue;
        };
        let Some(state) = parts.next() else {
            continue;
        };
        let model = parts
            .find_map(|tok| tok.strip_prefix("model:"))
            .map(|m| m.replace('_', " "))
            .unwrap_or_default();
        out.push(Device {
            serial: serial.to_string(),
            state: state.to_string(),
            model,
            emulator: serial.starts_with("emulator-"),
        });
    }
    out
}

/// Parses `emulator -list-avds` output into AVD names.
///
/// Ignores blank lines and `INFO` diagnostic lines emitted by the emulator binary.
///
/// # Examples
///
/// ```rust
/// use crawrad_project::android_run::parse_avds;
///
/// let avds = parse_avds("INFO    | Storing crashdata\n\nPixel_7_API_33\n");
/// assert_eq!(avds, vec!["Pixel_7_API_33"]);
/// ```
pub fn parse_avds(list_avds: &str) -> Vec<String> {
    list_avds
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("INFO"))
        .map(str::to_string)
        .collect()
}

/// Maps an Android `ro.product.cpu.abi` property to the `cargo-makepad` ABI flag.
///
/// # Examples
///
/// ```rust
/// use crawrad_project::android_run::abi_for_cpu;
///
/// assert_eq!(abi_for_cpu("arm64-v8a"), Some("aarch64"));
/// assert_eq!(abi_for_cpu("x86_64"), Some("x86_64"));
/// assert_eq!(abi_for_cpu("mips64"), None);
/// ```
pub fn abi_for_cpu(cpu_abi: &str) -> Option<&'static str> {
    match cpu_abi.trim() {
        "x86_64" => Some("x86_64"),
        "arm64-v8a" => Some("aarch64"),
        "armeabi-v7a" => Some("armv7"),
        "x86" => Some("i686"),
        _ => None,
    }
}

/// Maps a `cargo-makepad` ABI flag to its Rust target triple.
///
/// # Examples
///
/// ```rust
/// use crawrad_project::android_run::rust_triple;
///
/// assert_eq!(rust_triple("aarch64"), Some("aarch64-linux-android"));
/// assert_eq!(rust_triple("unknown"), None);
/// ```
pub fn rust_triple(abi: &str) -> Option<&'static str> {
    match abi.trim() {
        "x86_64" => Some("x86_64-linux-android"),
        "aarch64" => Some("aarch64-linux-android"),
        "armv7" => Some("armv7-linux-androideabi"),
        "i686" => Some("i686-linux-android"),
        _ => None,
    }
}

/// Returns the default Android application ID for a Cargo package name.
///
/// Hyphens are replaced with underscores because Android package identifiers
/// only allow ASCII letters, digits, and underscores in each segment.
///
/// # Examples
///
/// ```rust
/// use crawrad_project::android_run::app_id_for;
///
/// assert_eq!(app_id_for("my-mobile-app"), "dev.crawrad.my_mobile_app");
/// ```
pub fn app_id_for(package: &str) -> String {
    format!("dev.crawrad.{}", package.replace('-', "_"))
}

fn apk_label_slug(label: &str) -> String {
    let mut out = String::with_capacity(label.len() + 4);
    for c in label.chars() {
        if c == ' ' || c == '-' {
            out.push('_');
        } else if c.is_uppercase() {
            if !out.is_empty() && !out.ends_with('_') {
                out.push('_');
            }
            for lc in c.to_lowercase() {
                out.push(lc);
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Returns the expected APK output path produced by `cargo makepad android build`
/// for the given `--app-label`.
///
/// `cargo-makepad` derives the folder and `.apk` file stem from `--app-label` by
/// converting to snake_case (inserting `_` before inner uppercase letters and
/// replacing spaces and `-` with `_`).
///
/// # Examples
///
/// ```rust
/// use std::path::Path;
/// use crawrad_project::android_run::apk_path;
///
/// let path = apk_path(Path::new("/ws"), "GuiPhone");
/// assert!(path.ends_with("gui_phone.apk"));
/// ```
pub fn apk_path(root: &Path, label: &str) -> PathBuf {
    let slug = apk_label_slug(label);
    root.join("target")
        .join("makepad-android-apk")
        .join(&slug)
        .join("apk")
        .join(format!("{slug}.apk"))
}

/// Builds the `cargo` arguments for `cargo makepad android build`.
///
/// # Examples
///
/// ```rust
/// use std::path::Path;
/// use crawrad_project::android_run::packager_args;
///
/// let args = packager_args("x86_64", Path::new("/sdk"), "dev.crawrad.demo", "demo", "demo", false);
/// assert_eq!(args[0], "makepad");
/// assert!(args.contains(&"--abi=x86_64".to_string()));
/// ```
pub fn packager_args(
    abi: &str,
    sdk: &Path,
    app_id: &str,
    label: &str,
    package: &str,
    release: bool,
) -> Vec<String> {
    let mut args = vec![
        "makepad".to_string(),
        "android".to_string(),
        format!("--abi={abi}"),
        format!("--sdk-path={}", sdk.display()),
        format!("--package-name={app_id}"),
        format!("--app-label={label}"),
        "build".to_string(),
        "-p".to_string(),
        package.to_string(),
    ];
    if release {
        args.push("--release".to_string());
    }
    args
}

/// Extracts `(package_name, package_dir)` pairs for packages that have a `resources/` folder.
///
/// # Errors
///
/// Returns an error if `metadata_json` is not valid JSON or lacks a `packages` array.
///
/// # Examples
///
/// ```rust
/// use crawrad_project::android_run::markers_for;
///
/// let list = markers_for(r#"{"packages":[]}"#).unwrap();
/// assert!(list.is_empty());
/// ```
pub fn markers_for(metadata_json: &str) -> Result<Vec<(String, PathBuf)>, String> {
    let parsed: serde_json::Value = serde_json::from_str(metadata_json)
        .map_err(|e| format!("parsing cargo metadata failed: {e}"))?;
    let packages = parsed
        .get("packages")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| "cargo metadata missing packages array".to_string())?;
    let mut out = Vec::new();
    for pkg in packages {
        let Some(name) = pkg.get("name").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let Some(manifest_path) = pkg.get("manifest_path").and_then(serde_json::Value::as_str)
        else {
            continue;
        };
        let Some(pkg_dir) = Path::new(manifest_path).parent() else {
            continue;
        };
        if pkg_dir.join("resources").is_dir() {
            out.push((name.to_string(), pkg_dir.to_path_buf()));
        }
    }
    Ok(out)
}

/// Writes `<root>/target/<triple>/<profile>/<package>.path` resource marker files.
///
/// Cargo 1.95 moved build scripts to `build/<crate>/<hash>/out`, so
/// `makepad-widgets`'s own marker lands one level too deep, and the makepad
/// font crates have no build script at all. Writing these markers before
/// invoking `cargo-makepad` prevents a black screen and `"cannot load dependency …ttf"`
/// panic at launch.
///
/// # Errors
///
/// Returns an error if `cargo metadata` fails, its JSON cannot be parsed, or
/// the marker files cannot be written.
///
/// # Examples
///
/// ```no_run
/// use std::path::Path;
/// use crawrad_project::android_run::write_resource_markers;
///
/// let count = write_resource_markers(Path::new("/ws"), "aarch64-linux-android", "debug")?;
/// # Ok::<(), String>(())
/// ```
pub fn write_resource_markers(
    root: &Path,
    triple: &str,
    profile_folder: &str,
) -> Result<usize, String> {
    let call = crawrad_os::process::CargoCall::new(
        [
            "metadata",
            "--format-version",
            "1",
            "--filter-platform",
            triple,
        ],
        root,
    );
    let out = crawrad_os::process::wait(&mut call.command())?;
    if !out.success {
        return Err(out
            .report()
            .unwrap_or_else(|| "cargo metadata failed".to_string()));
    }
    let markers = markers_for(&out.stdout)?;
    let target_dir = root.join("target").join(triple).join(profile_folder);
    std::fs::create_dir_all(&target_dir)
        .map_err(|e| format!("cannot create target dir {}: {e}", target_dir.display()))?;
    for (name, folder) in &markers {
        let marker_file = target_dir.join(format!("{name}.path"));
        std::fs::write(&marker_file, folder.to_string_lossy().as_bytes())
            .map_err(|e| format!("cannot write marker {}: {e}", marker_file.display()))?;
    }
    Ok(markers.len())
}

/// Checks whether `cargo install --list` output contains the pinned `cargo-makepad` revision.
///
/// # Examples
///
/// ```rust
/// use crawrad_project::android_run::packager_installed;
///
/// assert!(packager_installed("cargo-makepad v1.0.0 (rev=a1868e19):\n"));
/// assert!(!packager_installed(""));
/// ```
pub fn packager_installed(cargo_install_list: &str) -> bool {
    let short_rev = &MAKEPAD_PACKAGER_REV[..8];
    cargo_install_list
        .lines()
        .any(|line| line.starts_with("cargo-makepad v") && line.contains(short_rev))
}

/// Returns whether the CrawRAD-managed Android SDK, NDK r25c, and OpenJDK 17 are present on disk.
///
/// # Examples
///
/// ```no_run
/// use crawrad_project::android_run::android_sdk_installed;
///
/// let _ok = android_sdk_installed();
/// ```
pub fn android_sdk_installed() -> bool {
    let sdk = android_sdk_dir();
    sdk.join("NDK").join("25.2.9519653").exists()
        && sdk.join("openjdk").exists()
        && sdk.join("android-33-ext4").exists()
}

/// Returns whether an Android emulator binary and at least one AVD are available on this machine.
///
/// # Examples
///
/// ```no_run
/// use crawrad_project::android_run::android_emulator_installed;
///
/// let _ok = android_emulator_installed();
/// ```
pub fn android_emulator_installed() -> bool {
    emulator_bin().is_some() && !avds().is_empty()
}

/// Selects the Android device to run on from connected `devices` and an optional `remembered` serial.
///
/// Prefers `remembered` when it is still connected in the `device` state; otherwise picks the
/// sole ready device, or returns an actionable refusal.
///
/// # Errors
///
/// Returns an error if no ready device is available or if multiple ready devices are connected
/// and `remembered` is not among them.
///
/// # Examples
///
/// ```rust
/// use crawrad_project::android_run::{Device, pick_target};
///
/// let devs = vec![Device {
///     serial: "emulator-5554".to_string(),
///     state: "device".to_string(),
///     model: "Pixel 7".to_string(),
///     emulator: true,
/// }];
/// let picked = pick_target(&devs, None).unwrap();
/// assert_eq!(picked.serial, "emulator-5554");
/// ```
pub fn pick_target(devices: &[Device], remembered: Option<&str>) -> Result<Device, String> {
    if let Some(serial) = remembered
        && let Some(dev) = devices
            .iter()
            .find(|d| d.serial == serial && d.state == "device")
    {
        return Ok(dev.clone());
    }

    let ready: Vec<&Device> = devices.iter().filter(|d| d.state == "device").collect();
    match ready.len() {
        1 => Ok(ready[0].clone()),
        0 => {
            if devices.iter().any(|d| d.state == "unauthorized") {
                Err(explain_failure("unauthorized"))
            } else {
                Err("no Android device — pick one in Run on, or start an emulator".to_string())
            }
        }
        _ => {
            let listed: Vec<String> = ready
                .iter()
                .map(|d| {
                    if d.model.is_empty() {
                        d.serial.clone()
                    } else {
                        format!("{} ({})", d.serial, d.model)
                    }
                })
                .collect();
            Err(format!(
                "several Android devices are connected ({}); pick one in Run on or pass `serial`",
                listed.join(", ")
            ))
        }
    }
}

/// Inspects the local machine for Android Rust targets, `cargo-makepad`, SDK/NDK, and emulator.
///
/// # Examples
///
/// ```no_run
/// use crawrad_project::android_run::setup_status;
///
/// let items = setup_status();
/// assert_eq!(items.len(), 4);
/// ```
pub fn setup_status() -> Vec<SetupItem> {
    use crate::environment::{Tool, ToolState};

    let statuses = crate::environment::check(&crate::environment_install::SystemProbe::default());
    let is_ok = |tool: Tool| {
        statuses
            .iter()
            .any(|s| s.tool == tool && matches!(s.state, ToolState::Installed { .. }))
    };

    vec![
        SetupItem {
            key: "rust_targets",
            label: "Android Rust targets",
            size: "90 MB",
            installed: is_ok(Tool::AndroidTargets),
            optional: false,
        },
        SetupItem {
            key: "packager",
            label: "cargo-makepad (Makepad 1.0)",
            size: "12 MB",
            installed: is_ok(Tool::AndroidPackager),
            optional: false,
        },
        SetupItem {
            key: "sdk",
            label: "Android SDK, NDK and Java 17",
            size: "1.3 GB",
            installed: is_ok(Tool::AndroidSdk),
            optional: false,
        },
        SetupItem {
            key: "emulator",
            label: "Android Emulator",
            size: "2.1 GB",
            installed: is_ok(Tool::AndroidEmulator),
            optional: true,
        },
    ]
}

/// Maps a raw build or `adb` failure report to an actionable message.
///
/// # Examples
///
/// ```rust
/// use crawrad_project::android_run::explain_failure;
///
/// assert!(explain_failure("adb: device unauthorized").contains("USB debugging"));
/// assert_eq!(explain_failure("first\nlast\n"), "last");
/// ```
pub fn explain_failure(report: &str) -> String {
    if report.contains("no library targets found") {
        return "this project has no src/lib.rs — an Android app is built as a library; recreate it from the Mobile template or add src/lib.rs with `pub mod app;`".to_string();
    }
    if report.contains("unauthorized") {
        return "the phone has not allowed this computer yet: unlock it and accept the USB debugging prompt".to_string();
    }
    if report.contains("no devices/emulators found") {
        return "no Android device is connected and no emulator is running".to_string();
    }
    if let Some(pos) = report.find("INSTALL_FAILED_") {
        let code: String = report[pos..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        return format!("{code}: the install was refused by the device");
    }
    report
        .lines()
        .map(str::trim)
        .rfind(|l| !l.is_empty())
        .unwrap_or(report)
        .to_string()
}

/// Lists connected Android devices and running emulators via `adb devices -l`.
///
/// # Errors
///
/// Returns an error if `adb` cannot be executed or exits with a failure status.
///
/// # Examples
///
/// ```no_run
/// use crawrad_project::android_run::devices;
///
/// let devs = devices()?;
/// # Ok::<(), String>(())
/// ```
pub fn devices() -> Result<Vec<Device>, String> {
    let mut cmd = crawrad_os::process::no_console(adb_bin());
    cmd.args(["devices", "-l"]);
    let out = crawrad_os::process::wait(&mut cmd)?;
    if !out.success {
        return Err(explain_failure(
            &out.report()
                .unwrap_or_else(|| "adb devices failed".to_string()),
        ));
    }
    let mut found = parse_devices(&out.stdout);
    // `adb devices` names an emulator by its system image ("sdk gphone64 x86
    // 64"); the person knows it by the AVD they created (`crawrad_pixel`).
    for dev in found
        .iter_mut()
        .filter(|d| d.emulator && d.state == "device")
    {
        let mut cmd = crawrad_os::process::no_console(adb_bin());
        cmd.args(["-s", &dev.serial, "emu", "avd", "name"]);
        if let Ok(named) = crawrad_os::process::wait(&mut cmd)
            && let Some(avd) = named
                .stdout
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty() && *l != "OK")
        {
            dev.model = avd.to_string();
        }
    }
    Ok(found)
}

/// Lists available Android Virtual Devices (AVDs) from `emulator -list-avds`.
///
/// # Examples
///
/// ```no_run
/// use crawrad_project::android_run::avds;
///
/// let list = avds();
/// ```
pub fn avds() -> Vec<String> {
    let Some(bin) = emulator_bin() else {
        return Vec::new();
    };
    let mut cmd = crawrad_os::process::no_console(bin);
    cmd.arg("-list-avds");
    let Ok(out) = crawrad_os::process::wait(&mut cmd) else {
        return Vec::new();
    };
    if !out.success {
        return Vec::new();
    }
    parse_avds(&out.stdout)
}

/// Launches an Android Virtual Device detached.
///
/// # Errors
///
/// Returns an error if the emulator binary cannot be found or fails to spawn.
///
/// # Examples
///
/// ```no_run
/// use crawrad_project::android_run::start_emulator;
///
/// start_emulator("Pixel_7_API_33")?;
/// # Ok::<(), String>(())
/// ```
pub fn start_emulator(avd: &str) -> Result<(), String> {
    let bin = emulator_bin().ok_or_else(|| {
        "Android emulator binary not found in ANDROID_HOME, ANDROID_SDK_ROOT, or LocalAppData\\Android\\Sdk".to_string()
    })?;
    let mut cmd = crawrad_os::process::no_console(bin);
    cmd.args(["-avd", avd, "-no-snapshot-save", "-no-boot-anim"]);
    crawrad_os::process::detach(&mut cmd)
}

#[derive(Debug, Clone)]
struct RunningApp {
    serial: String,
    app_id: String,
    pid: String,
}

type RunOutcome = Result<RunningApp, String>;
type Card = Arc<Mutex<crate::build_progress::BuildProgress>>;

fn write_card(card: &Card, change: impl FnOnce(&mut crate::build_progress::BuildProgress)) {
    change(&mut card.lock().unwrap_or_else(|e| e.into_inner()));
    crawrad_os::tasks::wake();
}

fn read_card(card: &Card) -> crate::build_progress::BuildProgress {
    card.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

fn push_log_line(buf: &Arc<Mutex<VecDeque<String>>>, version: &AtomicU64, line: String) {
    let mut guard = buf.lock().unwrap_or_else(|e| e.into_inner());
    if guard.len() >= LOG_CAPACITY {
        guard.pop_front();
    }
    guard.push_back(line);
    version.fetch_add(1, Ordering::Relaxed);
}

fn query_device_abi(serial: &str, emulator: bool) -> Result<&'static str, String> {
    let mut cmd = crawrad_os::process::no_console(adb_bin());
    cmd.args(["-s", serial, "shell", "getprop", "ro.product.cpu.abi"]);
    let out = crawrad_os::process::wait(&mut cmd)?;
    if !out.success {
        return Ok(if emulator { "x86_64" } else { "aarch64" });
    }
    let raw = out.stdout.trim();
    abi_for_cpu(raw).ok_or_else(|| format!("unsupported Android CPU ABI: {raw}"))
}

fn run_adb_checked(args: &[&str], fallback: &str) -> Result<String, String> {
    let mut cmd = crawrad_os::process::no_console(adb_bin());
    cmd.args(args);
    let out = crawrad_os::process::wait(&mut cmd)?;
    if !out.success {
        let raw = out.report().unwrap_or_else(|| fallback.to_string());
        return Err(explain_failure(&raw));
    }
    Ok(out.stdout)
}

fn poll_pid(serial: &str, app_id: &str) -> Option<String> {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        let mut cmd = crawrad_os::process::no_console(adb_bin());
        cmd.args(["-s", serial, "shell", "pidof", app_id]);
        if let Ok(out) = crawrad_os::process::wait(&mut cmd)
            && out.success
        {
            let pid = out.stdout.split_whitespace().next().unwrap_or("").trim();
            if !pid.is_empty() {
                return Some(pid.to_string());
            }
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    None
}

fn read_crash_buffer(serial: &str, log: &Arc<Mutex<VecDeque<String>>>, version: &AtomicU64) {
    let mut cmd = crawrad_os::process::no_console(adb_bin());
    cmd.args(["-s", serial, "logcat", "-d", "-b", "crash"]);
    if let Ok(out) = crawrad_os::process::wait(&mut cmd) {
        for line in out.stdout.lines() {
            let trimmed = line.trim_end();
            if !trimmed.is_empty() {
                push_log_line(log, version, trimmed.to_string());
            }
        }
    }
}

/// Manages building, installing, launching, and streaming logs for an Android run.
///
/// # Examples
///
/// ```rust
/// use crawrad_project::android_run::AndroidRun;
///
/// let run = AndroidRun::default();
/// assert!(!run.running());
/// assert!(!run.busy());
/// ```
#[derive(Default)]
pub struct AndroidRun {
    tasks: crawrad_os::tasks::TaskManager<RunOutcome>,
    targets_tasks: crawrad_os::tasks::TaskManager<(Vec<Device>, Vec<String>)>,
    /// Injectable Rust target check/install gate for testing without `rustup`.
    pub target: TargetGate,
    card: Option<Card>,
    started: Option<Instant>,
    running_app: Option<RunningApp>,
    selected: Option<String>,
    cached_devices: Vec<Device>,
    cached_avds: Vec<String>,
    log: Arc<Mutex<VecDeque<String>>>,
    log_version: Arc<AtomicU64>,
    log_stop: Option<Arc<AtomicBool>>,
    /// The `adb logcat` child, so Stop can kill it: the reader thread is
    /// blocked in `read_line` and a flag alone never wakes it while the app
    /// writes nothing.
    log_child: Arc<Mutex<Option<std::process::Child>>>,
    log_thread: Option<JoinHandle<()>>,
}

impl AndroidRun {
    /// Remembers the chosen Android device serial for this session.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crawrad_project::android_run::AndroidRun;
    ///
    /// let mut run = AndroidRun::default();
    /// run.select("emulator-5554");
    /// assert_eq!(run.selected(), Some("emulator-5554"));
    /// ```
    pub fn select(&mut self, serial: impl Into<String>) {
        self.selected = Some(serial.into());
    }

    /// Returns the remembered Android device serial for this session, if any.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crawrad_project::android_run::AndroidRun;
    ///
    /// let run = AndroidRun::default();
    /// assert_eq!(run.selected(), None);
    /// ```
    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// Refreshes connected Android devices and AVDs in a background task without blocking the UI thread.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use crawrad_project::android_run::AndroidRun;
    ///
    /// let mut run = AndroidRun::default();
    /// run.refresh_targets();
    /// ```
    pub fn refresh_targets(&mut self) {
        if self.targets_tasks.is_running("android-targets") {
            return;
        }
        self.targets_tasks.spawn("android-targets", |reporter| {
            let devs = devices().unwrap_or_default();
            let avd_list = avds();
            reporter.done((devs, avd_list));
        });
    }

    /// Returns the last cached `(devices, avds)` pair from [`Self::refresh_targets`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crawrad_project::android_run::AndroidRun;
    ///
    /// let run = AndroidRun::default();
    /// assert_eq!(run.targets(), (&[][..], &[][..]));
    /// ```
    pub fn targets(&self) -> (&[Device], &[String]) {
        (&self.cached_devices, &self.cached_avds)
    }

    /// Returns `<app_id> · <device>` while an Android app is running.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crawrad_project::android_run::AndroidRun;
    ///
    /// let run = AndroidRun::default();
    /// assert_eq!(run.running_header(), None);
    /// ```
    pub fn running_header(&self) -> Option<String> {
        self.running_app
            .as_ref()
            .map(|app| format!("{} · {}", app.app_id, app.serial))
    }

    /// Returns a monotonic counter incremented whenever what the window shows
    /// about Android changes: a device log line, a clear, or a new device list.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crawrad_project::android_run::AndroidRun;
    ///
    /// let run = AndroidRun::default();
    /// assert_eq!(run.log_version(), 0);
    /// ```
    pub fn log_version(&self) -> u64 {
        self.log_version.load(Ordering::Relaxed)
    }
    /// Whether a Run is still packaging, installing or launching.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crawrad_project::android_run::AndroidRun;
    ///
    /// let run = AndroidRun::default();
    /// assert!(!run.busy());
    /// ```
    pub fn busy(&self) -> bool {
        self.tasks.is_running("android-run")
    }

    /// Starts packaging, installing, and launching `package` on `device`.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use std::path::Path;
    /// use crawrad_project::android_run::{AndroidRun, Device};
    ///
    /// let mut run = AndroidRun::default();
    /// let dev = Device {
    ///     serial: "emulator-5554".to_string(),
    ///     state: "device".to_string(),
    ///     model: "Pixel 7".to_string(),
    ///     emulator: true,
    /// };
    /// let status = run.start(Path::new("/ws"), "demo", &dev);
    /// assert!(status.contains("demo"));
    /// ```
    pub fn start(&mut self, root: &Path, package: &str, device: &Device) -> String {
        // A new Run starts a clean log, as an IDE's Output does: the lines of
        // the run before would otherwise sit on top of this one's.
        self.stop_log_reader();
        self.running_app = None;
        self.clear_log();
        let root = root.to_path_buf();
        let package = package.to_string();
        let device = device.clone();
        let (missing, install) = (self.target.missing, self.target.install);
        let app_id = app_id_for(&package);
        let sdk = android_sdk_dir();
        let model_label = if device.model.is_empty() {
            device.serial.clone()
        } else {
            device.model.clone()
        };

        let card: Card = Arc::new(Mutex::new(crate::build_progress::BuildProgress::new(
            "Running",
            &package,
            &format!("cargo makepad android build -p {package}"),
        )));
        self.card = Some(Arc::clone(&card));
        self.started = Some(Instant::now());
        let log = Arc::clone(&self.log);
        let log_version = Arc::clone(&self.log_version);
        let said = format!("building {package} for {model_label}…");

        self.tasks.spawn("android-run", move |reporter| {
            let say = |action: &str, what: &str| write_card(&card, |c| c.stage(action, what));

            let abi = match query_device_abi(&device.serial, device.emulator) {
                Ok(abi) => abi,
                Err(why) => {
                    write_card(&card, |c| c.append_log_line(why.clone()));
                    reporter.done(Err(why));
                    return;
                }
            };
            let Some(triple) = rust_triple(abi) else {
                let why = format!("no Rust target triple for ABI {abi}");
                write_card(&card, |c| c.append_log_line(why.clone()));
                reporter.done(Err(why));
                return;
            };

            if missing(triple) {
                say("Installing", &format!("the {triple} target"));
                reporter.progress(format!("installing the {triple} target…"));
                let mut watch = |line: &str| write_card(&card, |c| c.append_log_line(line));
                if let Err(why) = install(triple, &mut watch) {
                    write_card(&card, |c| c.append_log_line(why.clone()));
                    reporter.done(Err(why));
                    return;
                }
            }

            say("Preparing", "resources");
            reporter.progress("preparing Android resources…");
            if let Err(why) = write_resource_markers(&root, triple, "debug") {
                write_card(&card, |c| c.append_log_line(why.clone()));
                reporter.done(Err(why));
                return;
            }

            say("Packaging", "the APK");
            reporter.progress(format!("packaging {package} APK…"));
            let label = package.clone();
            let args = packager_args(abi, &sdk, &app_id, &label, &package, false);
            // The packager exits 0 even when rustc fails, so success is the APK
            // existing -- and yesterday's APK must not pass for today's.
            let apk = apk_path(&root, &label);
            let _ = std::fs::remove_file(&apk);
            let mut cmd = crawrad_os::process::no_console("cargo");
            cmd.args(&args)
                .env("CARGO_TERM_COLOR", "never")
                .current_dir(&root);
            let outcome = match crawrad_os::process::stream(
                &mut cmd,
                |pipe, line| write_card(&card, |c| c.feed(pipe, line)),
                || false,
            ) {
                Ok(out) => out,
                Err(why) => {
                    write_card(&card, |c| c.append_log_line(why.clone()));
                    reporter.done(Err(why));
                    return;
                }
            };
            if !outcome.success || !apk.is_file() {
                let raw = outcome
                    .report()
                    .unwrap_or_else(|| "android packaging failed".to_string());
                let why = explain_failure(&raw);
                write_card(&card, |c| c.append_log_line(why.clone()));
                reporter.done(Err(why));
                return;
            }

            let apk_str = apk.to_string_lossy().into_owned();
            say("Installing", &format!("on {model_label}"));
            reporter.progress(format!("installing on {model_label}…"));
            if let Err(why) = run_adb_checked(
                &["-s", &device.serial, "install", "-r", &apk_str],
                "adb install failed",
            ) {
                write_card(&card, |c| c.append_log_line(why.clone()));
                reporter.done(Err(why));
                return;
            }

            say("Launching", &package);
            reporter.progress(format!("launching {package}…"));
            let component = format!("{app_id}/.MakepadApp");
            if let Err(why) = run_adb_checked(
                &[
                    "-s",
                    &device.serial,
                    "shell",
                    "am",
                    "start",
                    "-n",
                    &component,
                ],
                "adb am start failed",
            ) {
                write_card(&card, |c| c.append_log_line(why.clone()));
                reporter.done(Err(why));
                return;
            }

            let Some(pid) = poll_pid(&device.serial, &app_id) else {
                read_crash_buffer(&device.serial, &log, &log_version);
                let why = "the app closed at launch — see the device log".to_string();
                write_card(&card, |c| c.append_log_line(why.clone()));
                reporter.done(Err(why));
                return;
            };

            reporter.done(Ok(RunningApp {
                serial: device.serial,
                app_id,
                pid,
            }));
        });

        said
    }

    /// Drains background task events and starts log streaming when launch succeeds.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crawrad_project::android_run::AndroidRun;
    ///
    /// let mut run = AndroidRun::default();
    /// assert!(run.pump().is_none());
    /// ```
    pub fn pump(&mut self) -> Option<String> {
        for (_, event) in self.targets_tasks.drain() {
            if let crawrad_os::tasks::TaskEvent::Done((devs, avd_list)) = event {
                self.cached_devices = devs;
                self.cached_avds = avd_list;
                // The Run on button names the device: it must be redrawn.
                self.log_version.fetch_add(1, Ordering::Relaxed);
            }
        }
        let mut answer = None;
        for (_, event) in self.tasks.drain() {
            match event {
                crawrad_os::tasks::TaskEvent::Progress(text) => {
                    answer = Some(text);
                }
                crawrad_os::tasks::TaskEvent::Done(Ok(app)) => {
                    self.stop_log_reader();
                    self.start_log_reader(&app.serial, &app.pid);
                    let msg = format!("running {} on {} (pid {})", app.app_id, app.serial, app.pid);
                    self.end_card(true, &msg);
                    self.running_app = Some(app);
                    answer = Some(msg);
                }
                crawrad_os::tasks::TaskEvent::Done(Err(e))
                | crawrad_os::tasks::TaskEvent::Failed(e) => {
                    self.end_card(false, &e);
                    answer = Some(format!("android run failed: {e}"));
                }
            }
        }
        answer
    }

    /// Returns a snapshot of the Run progress card, if one exists.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crawrad_project::android_run::AndroidRun;
    ///
    /// let run = AndroidRun::default();
    /// assert!(run.card().is_none());
    /// ```
    pub fn card(&self) -> Option<crate::build_progress::BuildProgress> {
        self.card.as_ref().map(read_card)
    }

    /// Whether an Android app is currently tracked as running.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crawrad_project::android_run::AndroidRun;
    ///
    /// let run = AndroidRun::default();
    /// assert!(!run.running());
    /// ```
    pub fn running(&self) -> bool {
        self.running_app.is_some()
    }

    /// Stops the running Android app (`am force-stop`) and its logcat reader thread.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use crawrad_project::android_run::AndroidRun;
    ///
    /// let mut run = AndroidRun::default();
    /// assert!(!run.stop());
    /// ```
    pub fn stop(&mut self) -> bool {
        self.stop_log_reader();
        let Some(app) = self.running_app.take() else {
            return false;
        };
        let mut cmd = crawrad_os::process::no_console(adb_bin());
        cmd.args(["-s", &app.serial, "shell", "am", "force-stop", &app.app_id]);
        let _ = crawrad_os::process::wait(&mut cmd);
        true
    }

    /// Returns up to the last `n` lines from the device log buffer.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crawrad_project::android_run::AndroidRun;
    ///
    /// let run = AndroidRun::default();
    /// assert!(run.log_tail(50).is_empty());
    /// ```
    pub fn log_tail(&self, n: usize) -> Vec<String> {
        let guard = self.log.lock().unwrap_or_else(|e| e.into_inner());
        let len = guard.len();
        let skip = len.saturating_sub(n);
        guard.iter().skip(skip).cloned().collect()
    }

    /// Clears the in-memory device log buffer.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use crawrad_project::android_run::AndroidRun;
    ///
    /// let mut run = AndroidRun::default();
    /// run.clear_log();
    /// assert!(run.log_tail(10).is_empty());
    /// ```
    pub fn clear_log(&mut self) {
        self.log.lock().unwrap_or_else(|e| e.into_inner()).clear();
        self.log_version.fetch_add(1, Ordering::Relaxed);
    }

    fn start_log_reader(&mut self, serial: &str, pid: &str) {
        let stop = Arc::new(AtomicBool::new(false));
        let stop_flag = Arc::clone(&stop);
        let log = Arc::clone(&self.log);
        let log_version = Arc::clone(&self.log_version);
        let mut cmd = crawrad_os::process::no_console(adb_bin());
        cmd.args(["-s", serial, "logcat", "-v", "time", "--pid", pid])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let Ok(mut child) = cmd.spawn() else {
            return;
        };
        let Some(stdout) = child.stdout.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return;
        };
        *self.log_child.lock().unwrap_or_else(|e| e.into_inner()) = Some(child);

        let thread = spawn(move || {
            for line in BufReader::new(stdout).lines() {
                if stop_flag.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(line) = line else {
                    break;
                };
                push_log_line(&log, &log_version, line);
            }
        });

        self.log_stop = Some(stop);
        self.log_thread = Some(thread);
    }

    fn stop_log_reader(&mut self) {
        if let Some(stop) = self.log_stop.take() {
            stop.store(true, Ordering::SeqCst);
        }
        // Killing the child closes its pipe, which is what ends the reader's
        // blocked `read_line`; only then is the join safe.
        if let Some(mut child) = self
            .log_child
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            let _ = child.kill();
            let _ = child.wait();
        }
        if let Some(handle) = self.log_thread.take() {
            let _ = handle.join();
        }
    }

    fn end_card(&mut self, success: bool, last: &str) {
        let Some(card) = self.card.as_ref() else {
            return;
        };
        let elapsed = self.started.map(|t| t.elapsed()).unwrap_or_default();
        write_card(card, |c| {
            c.append_log_line(last.to_string());
            c.finish(crate::build_progress::Finish {
                success,
                cancelled: false,
                errors: usize::from(!success),
                warnings: 0,
                elapsed,
            });
        });
    }
}

fn to_run_on_devices(devs: &[Device]) -> Vec<crawrad_actions::menu::RunOnDevice<'_>> {
    devs.iter()
        .map(|d| crawrad_actions::menu::RunOnDevice {
            serial: &d.serial,
            state: &d.state,
            model: &d.model,
            emulator: d.emulator,
        })
        .collect()
}

/// Builds the title bar `Run on` menu rows for `member` and the cached targets in `run`.
pub fn run_on_menu_rows(
    member: Option<&Path>,
    run: &AndroidRun,
) -> Vec<crawrad_actions::menu::Row> {
    let desktop = member.is_some_and(|m| {
        crate::platforms::chosen_family(m) == crate::platforms::PlatformFamily::Desktop
    });
    let (devs, avds) = run.targets();
    let list = to_run_on_devices(devs);
    crawrad_actions::menu::run_on_rows(desktop, &list, avds, run.selected())
}

/// Returns the `Run on: <target>` title bar button text for `member` and `run`.
pub fn run_on_button_label(member: Option<&Path>, run: &AndroidRun) -> String {
    let desktop = member.is_some_and(|m| {
        crate::platforms::chosen_family(m) == crate::platforms::PlatformFamily::Desktop
    });
    let (devs, _) = run.targets();
    let list = to_run_on_devices(devs);
    crawrad_actions::menu::run_on_button_label(desktop, &list, run.selected())
}

/// The `Run on` button's text, or `None` when the project does not build
/// for Mobile and the button is not shown at all (#157).
pub fn run_on_label(member: Option<&Path>, run: &AndroidRun) -> Option<String> {
    use crate::platforms::{PlatformFamily, families_of_member};
    let mobile = member.is_some_and(|m| families_of_member(m).contains(&PlatformFamily::Mobile));
    mobile.then(|| run_on_button_label(member, run))
}

/// Whether Run goes to Android: the project chose the Mobile family (#157).
pub fn runs_on_android(member: &Path) -> bool {
    crate::platforms::chosen_family(member) == crate::platforms::PlatformFamily::Mobile
}

impl AndroidRun {
    /// Starts a Run on the device Run on chose, or on the only one connected.
    ///
    /// # Errors
    ///
    /// The status line when no Run can start: one is already in progress, or
    /// no device can be picked (the device list is refreshed for the next try).
    pub fn run_chosen(&mut self, root: &Path, package: &str) -> Result<String, String> {
        if self.busy() {
            return Err("an Android run is already in progress".into());
        }
        match pick_target(self.targets().0, self.selected()) {
            Ok(device) => Ok(self.start(root, package, &device)),
            Err(why) => {
                self.refresh_targets();
                Err(why)
            }
        }
    }
}

/// What a `project.run_on` pick asks the window to do next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunOnOutcome {
    /// Done; the status line to show, when there is one.
    Said(Option<String>),
    /// The pick was "Android setup…": open the Environment Check.
    OpenSetup,
}

/// Applies a `project.run_on` pick: the platform is remembered in the
/// project, the device in `run` (session only), an emulator is started.
pub fn apply_run_on(
    member: Option<&Path>,
    run: &mut AndroidRun,
    target: crawrad_actions::RunOnTarget,
) -> RunOnOutcome {
    use crate::platforms::{PlatformFamily, remember_family};
    use crawrad_actions::RunOnTarget;
    let remember = |family| member.map(|m| remember_family(m, family)).transpose();
    let said = match target {
        RunOnTarget::Desktop => remember(PlatformFamily::Desktop).err(),
        RunOnTarget::Device { serial } => {
            let failed = remember(PlatformFamily::Mobile).err();
            run.select(serial);
            failed
        }
        RunOnTarget::Emulator { avd } => Some(match start_emulator(&avd) {
            Ok(()) => format!("starting {avd} — it appears under CONNECTED when it has booted"),
            Err(why) => why,
        }),
        RunOnTarget::Setup => return RunOnOutcome::OpenSetup,
    };
    RunOnOutcome::Said(said)
}

impl Drop for AndroidRun {
    fn drop(&mut self) {
        self.stop_log_reader();
    }
}

#[cfg(test)]
#[path = "test/android_run/test.rs"]
mod android_run_test;
