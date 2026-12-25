//! Web application running and packaging for WebAssembly browser targets.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::{JoinHandle, spawn};
use std::time::Duration;

use crawrad_note::note;

use crate::rust_target::TargetGate;

/// The one target a browser build needs.
const WEB_TARGET: &str = "wasm32-unknown-unknown";

/// Something a browser Run just did, on its way to the page (#159).
///
/// Two kinds, because two voices: cargo's own lines, which the Run card
/// already knows how to read, and the steps the IDE takes itself, which it
/// had no way of hearing.
#[note("web-run-step")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step<'a> {
    Stage {
        action: &'a str,
        what: &'a str,
    },
    Cargo {
        pipe: crawrad_os::process::Pipe,
        line: &'a str,
    },
}

/// `cargo metadata` of the workspace at `root` (`call` says whether with dependencies).
fn metadata(call: crawrad_os::process::CargoCall) -> Result<crate::workspace::Metadata, String> {
    let out = crawrad_os::process::wait(&mut call.command())?;
    if !out.success {
        return Err(out
            .report()
            .unwrap_or_else(|| "cargo metadata failed".into()));
    }
    serde_json::from_str(&out.stdout).map_err(|e| format!("parsing cargo metadata failed: {e}"))
}

/// Whether the project at `member` is being built for the browser.
///
/// Its own `Cargo.toml` and `.crawrad/`, never `cargo metadata`: the Toolbox
/// and the Designer ask this while they draw.
///
/// For a project of one family this is simply that family. For a
/// multi-platform project (#182) it is the platform the person chose, so the
/// design surface draws the page they are actually building -- one question
/// with one answer, shared by Run, Build and the Designer.
#[note("web-run-is-web-member")]
pub fn is_web_member(member: &Path) -> bool {
    crate::platforms::chosen_family(member) == crate::platforms::PlatformFamily::Web
}

#[note("web-run-index-html")]
pub fn index_html(wasm: &str, live: bool) -> String {
    // The page the IDE SERVES watches for a new build and reloads itself
    // (#155). The page somebody PUBLISHES must not: there is no `/$watch`
    // on a static host, the script reads the error as the server having gone
    // away, and reloads every 500 ms for ever. One flag, because one of
    // these two pages ends up on somebody else's site.
    let watch = match live {
        true => "<script type='module' src='./makepad_platform/auto_reload.js'></script>\n",
        false => "",
    };
    format!(
        "<!DOCTYPE html>\n\
<html>\n\
<head>\n\
<meta charset='utf-8'>\n\
<meta name='viewport' content='width=device-width, initial-scale=1.0, user-scalable=no'>\n\
<title>{wasm}</title>\n\
<script type='module'>\n\
import {{WasmWebGL}} from './makepad_platform/web_gl.js'\n\
const wasm = await WasmWebGL.fetch_and_instantiate_wasm('./{wasm}.wasm');\n\
class MyWasmApp {{\n    \
constructor(wasm) {{\n        \
let canvas = document.getElementsByClassName('full_canvas')[0];\n        \
this.webgl = new WasmWebGL(wasm, this, canvas);\n    \
}}\n\
}}\n\
let app = new MyWasmApp(wasm);\n\
</script>\n\
<link rel='stylesheet' type='text/css' href='./makepad_platform/full_canvas.css'>\n\
{watch}\
</head>\n\
<body>\n\
<canvas class='full_canvas'></canvas>\n\
<div class='canvas_loader'><div>Loading..</div></div>\n\
</body>\n\
</html>\n"
    )
}

fn copy_dir_all(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_all(&from, &to)?;
        } else {
            std::fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

/// A wasm build's failure, said in words the person can act on.
///
/// Only one failure gets its own sentence, and it is the one that is not
/// their fault: a missing target. `error[E0463]: can't find crate for 'std'`
/// is a true sentence about nothing they did, and it is what this path
/// showed until #158. Every other failure is theirs to read, and is passed
/// through untouched.
#[note("web-run-explain-failure")]
pub fn explain_failure(report: &str) -> String {
    let Some(triple) = crate::rust_target::asked_for(report) else {
        return report.to_string();
    };
    // Reached when the check before the build could not be made -- no
    // rustup on this machine -- or when the install itself failed. Either
    // way the IDE cannot do it for them, so it says what to run.
    format!(
        "this machine has no {triple} target, which is what a browser build \
         needs. Install it with `rustup target add {triple}` and Run again.\n\n{report}"
    )
}

#[note("web-run-build-package")]
pub fn build_package(root: &Path, package: &str) -> Result<PathBuf, String> {
    build_package_watched(root, package, &mut |_| {})
}

/// The same, telling `watch` every step as it happens (#159).
///
/// A browser Run is four steps, and three of them are not cargo: the Run
/// card could only ever say `Running demo…` because nothing here spoke
/// while it worked.
#[note("web-run-build-package-watched")]
pub fn build_package_watched(
    root: &Path,
    package: &str,
    watch: &mut dyn FnMut(Step<'_>),
) -> Result<PathBuf, String> {
    // With dependencies: their `resources/` folders go into the page.
    let call = crawrad_os::process::CargoCall::new(["metadata", "--format-version", "1"], root);
    let metadata = metadata(call)?;
    let target_dir = &metadata.target_directory;
    let args = ["build", "--target", WEB_TARGET, "--release", "-p", package];
    watch(Step::Stage {
        action: "Building",
        what: &format!("{package} for the browser"),
    });
    let mut command = crawrad_os::process::CargoCall::new(args, root).progress_command();
    let outcome = crawrad_os::process::stream(
        &mut command,
        |pipe, line| watch(Step::Cargo { pipe, line }),
        || false,
    )?;
    if !outcome.success {
        return Err(explain_failure(
            &outcome
                .report()
                .unwrap_or_else(|| "wasm build failed".to_string()),
        ));
    }

    watch(Step::Stage {
        action: "Packaging",
        what: &format!("{package} as a page"),
    });
    let package_dir = target_dir.join("crawrad-web").join(package);
    std::fs::create_dir_all(&package_dir).map_err(|e| format!("cannot create package dir: {e}"))?;

    let wasm_file_name = format!("{}.wasm", package.replace('-', "_"));
    let wasm_src = target_dir
        .join(WEB_TARGET)
        .join("release")
        .join(&wasm_file_name);
    let wasm_dst = package_dir.join(format!("{package}.wasm"));
    if !wasm_src.exists() {
        return Err(format!("wasm artifact not found at {}", wasm_src.display()));
    }
    std::fs::copy(&wasm_src, &wasm_dst).map_err(|e| format!("cannot copy wasm artifact: {e}"))?;

    for p in &metadata.packages {
        let Some(pkg_dir) = p.manifest_path.parent() else {
            continue;
        };

        if p.name == "makepad-wasm-bridge" {
            let bridge_src = pkg_dir.join("src").join("wasm_bridge.js");
            if bridge_src.exists() {
                let bridge_dst_dir = package_dir.join("makepad_wasm_bridge");
                std::fs::create_dir_all(&bridge_dst_dir)
                    .map_err(|e| format!("cannot create makepad_wasm_bridge dir: {e}"))?;
                std::fs::copy(&bridge_src, bridge_dst_dir.join("wasm_bridge.js"))
                    .map_err(|e| format!("cannot copy wasm_bridge.js: {e}"))?;
            }
        }

        if p.name == "makepad-platform" {
            let web_src_dir = pkg_dir.join("src").join("os").join("web");
            if web_src_dir.is_dir() {
                let platform_dst_dir = package_dir.join("makepad_platform");
                std::fs::create_dir_all(&platform_dst_dir)
                    .map_err(|e| format!("cannot create makepad_platform dir: {e}"))?;
                let files = [
                    "web_gl.js",
                    "web.js",
                    "web_worker.js",
                    "audio_worklet.js",
                    "auto_reload.js",
                    "full_canvas.css",
                ];
                for f in files {
                    let src_file = web_src_dir.join(f);
                    if src_file.exists() {
                        std::fs::copy(&src_file, platform_dst_dir.join(f))
                            .map_err(|e| format!("cannot copy {f}: {e}"))?;
                    }
                }
            }
        }

        let res_dir = pkg_dir.join("resources");
        if res_dir.is_dir() {
            let pkg_ident = p.name.replace('-', "_");
            let res_dst = package_dir.join(&pkg_ident).join("resources");
            copy_dir_all(&res_dir, &res_dst)
                .map_err(|e| format!("cannot copy resources for {}: {e}", p.name))?;
        }
    }

    let html = index_html(package, true);
    std::fs::write(package_dir.join("index.html"), html)
        .map_err(|e| format!("cannot write index.html: {e}"))?;

    Ok(package_dir)
}

/// The file that says a folder is ours to replace.
///
/// Publishing twice has to leave the SECOND build behind, not the two
/// mixed: a stale `.wasm` beside a fresh `index.html` is a page that half
/// works, and the person has no way to see it. So a publish empties its
/// folder first -- and a program that empties folders needs to be very sure
/// whose folder it is. This marker is that certainty: no marker, no
/// deleting, and a sentence instead.
#[note("web-run-publish-marker")]
pub const PUBLISH_MARKER: &str = ".crawrad-web-publish";

/// **Makes the folder ready to receive a page**, or refuses to touch it.
///
/// Three answers, and the third is the one that matters: a folder of ours
/// is emptied, an empty folder is left alone, and **anything else is
/// refused** -- with a sentence, having deleted nothing. A publisher that
/// clears whatever folder it is pointed at is one typo away from taking
/// somebody's work, and the typo is theirs to survive, not to regret.
///
/// Emptying at all is not tidiness: publishing twice has to leave the
/// SECOND build behind and not the two mixed, because a stale `.wasm`
/// beside a fresh `index.html` is a page that half works and says nothing.
///
/// # Errors
///
/// When the path is a file, and when the folder holds something that no
/// publish of ours wrote.
#[note("web-run-clear-destination")]
pub fn clear_destination(into: &Path) -> Result<(), String> {
    if !into.exists() {
        return Ok(());
    }
    if !into.is_dir() {
        return Err(format!("{} is a file, not a folder", into.display()));
    }
    let ours = into.join(PUBLISH_MARKER).is_file();
    let empty = std::fs::read_dir(into)
        .map(|mut d| d.next().is_none())
        .unwrap_or(false);
    if ours {
        return std::fs::remove_dir_all(into)
            .map_err(|e| format!("cannot clear {}: {e}", into.display()));
    }
    if empty {
        return Ok(());
    }
    Err(format!(
        "{} already holds something that is not a published page. Choose an          empty folder, or one published before.",
        into.display()
    ))
}

/// **Publishes a web project as a plain folder**, ready for any static host.
///
/// It is the page the dev server already serves, copied out of
/// `target/` to somewhere the person keeps: `index.html`, the `.wasm`, the
/// JavaScript that loads it, and every `resources/` folder the build
/// gathered. Nothing of ours runs in the middle -- that is the whole point
/// of the issue (#156).
///
/// # Errors
///
/// With the build's own words when the build failed, and with a sentence of
/// ours when the folder is somebody else's: an existing folder is emptied
/// ONLY when it carries [`PUBLISH_MARKER`], which no folder has unless a
/// publish of ours wrote it.
#[note("web-run-publish")]
pub fn publish(root: &Path, package: &str, into: &Path) -> Result<PathBuf, String> {
    publish_watched(root, package, into, &mut |_| {})
}

/// Publishes the web member into `<member>/publish`; returns a status line.
#[note("web-run-publish-member")]
pub fn publish_member(root: Option<&Path>, member: Option<&Path>) -> String {
    let Some(root) = root else {
        return "no Cargo project open — nothing to publish".into();
    };
    let Some(member) = member else {
        return "no project selected — nothing to publish".into();
    };
    if !is_web_member(member) {
        return "this project does not build for the browser — choose the Web platform first"
            .into();
    }
    let package = crate::generator::package_name_in(member);
    let into = member.join("publish");
    match publish(root, &package, &into) {
        Ok(folder) => format!("published — {}", folder.display()),
        Err(why) => why,
    }
}

/// The same, telling `watch` every step as it happens.
///
/// # Errors
///
/// As [`publish`].
#[note("web-run-publish-watched")]
pub fn publish_watched(
    root: &Path,
    package: &str,
    into: &Path,
    watch: &mut dyn FnMut(Step<'_>),
) -> Result<PathBuf, String> {
    clear_destination(into)?;
    let built = build_package_watched(root, package, watch)?;
    watch(Step::Stage {
        action: "Publishing",
        what: &format!("{package} to {}", into.display()),
    });
    copy_dir_all(&built, into).map_err(|e| format!("cannot copy the page: {e}"))?;
    // The served page watches for a new build; the published one must not,
    // and this is the only place that knows which is which (#155).
    std::fs::write(into.join("index.html"), index_html(package, false))
        .map_err(|e| format!("cannot write index.html: {e}"))?;
    std::fs::write(
        into.join(PUBLISH_MARKER),
        "crawrad web publish
",
    )
    .map_err(|e| format!("cannot mark the folder: {e}"))?;
    Ok(into.to_path_buf())
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|s| s.to_str()).unwrap_or("") {
        "html" | "htm" => "text/html",
        "wasm" => "application/wasm",
        "js" | "mjs" => "text/javascript",
        "css" => "text/css",
        "ttf" => "application/ttf",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "svg" => "image/svg+xml",
        _ => "application/octet-stream",
    }
}

/// How many builds this server has served, and whether one is running.
///
/// The page polls for a change, so the whole conversation is two numbers:
/// a generation it compares with its own, and a flag that lets it say
/// "Rebuilding…" in the tab's title while it waits.
#[note("web-run-build-state")]
#[derive(Debug, Default)]
pub struct BuildState {
    pub generation: AtomicUsize,
    pub building: AtomicBool,
    /// The generation the page was last given: a build that lands between two
    /// questions of the page is newer than this one.
    pub given: AtomicUsize,
}

/// How long the page waits to hear that a build is running. It asks again as
/// soon as it hears, so with no wait it would ask without a pause.
const BUILDING_PAUSE: Duration = Duration::from_millis(500);

/// Answers `auto_reload.js`, holding the request while nothing has changed.
///
/// A long poll and not a socket: the script was written for a long poll,
/// and a server that answered at once would turn its retry into a spin.
/// Thirty seconds, under the script's own sixty, so the silence always ends
/// on our side.
///
/// `201` is the script's keepalive -- it asks again. `200` with a
/// `file_change` makes it reload, and with a `build_start` it writes
/// "Rebuilding application..." in the tab's title and keeps waiting.
fn answer_watch(stream: &mut TcpStream, build: &BuildState) {
    let given = build.given.load(Ordering::SeqCst);
    let asked = std::time::Instant::now();
    while asked.elapsed() < Duration::from_secs(30) {
        if build.generation.load(Ordering::SeqCst) != given {
            return say_json(stream, "{\"type\":\"file_change\"}");
        }
        // One answer per request. The script asks again straight away, and
        // it is that next ask which will carry the reload.
        if build.building.load(Ordering::SeqCst) && asked.elapsed() >= BUILDING_PAUSE {
            return say_json(stream, "{\"type\":\"build_start\"}");
        }
        std::thread::sleep(Duration::from_millis(120));
    }
    let resp = "HTTP/1.1 201 Created\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    let _ = stream.write_all(resp.as_bytes());
}

/// One JSON line, with the header the script needs to read it.
fn say_json(stream: &mut TcpStream, body: &str) {
    let resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(resp.as_bytes());
}

fn handle_connection(mut stream: TcpStream, dir: &Path, build: &BuildState) {
    let mut buf = [0u8; 4096];
    let Ok(n) = stream.read(&mut buf) else {
        return;
    };
    if n == 0 {
        return;
    }
    let req_str = String::from_utf8_lossy(&buf[..n]);
    let Some(first_line) = req_str.lines().next() else {
        return;
    };
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let raw_path = parts.next().unwrap_or("");

    let clean_path = raw_path
        .split('?')
        .next()
        .unwrap_or("")
        .split('#')
        .next()
        .unwrap_or("");

    // The page's own long poll (#155). `auto_reload.js` asks here and waits:
    // 200 with a `file_change` makes it reload, 201 means nothing yet and
    // ask again. Answered BEFORE the path check, because `$watch` is not a
    // file and never will be one.
    if clean_path.trim_start_matches('/').starts_with("$watch") {
        answer_watch(&mut stream, build);
        return;
    }
    let rel_path = clean_path.trim_start_matches('/');
    let rel_path = if rel_path.is_empty() {
        "index.html"
    } else {
        rel_path
    };
    // Only plain names below the folder: `..`, `C:/…` and `\\server` would make `join` leave it.
    // `:` is refused everywhere, so the answer does not depend on the host OS.
    let inside = !rel_path.contains(['\\', ':'])
        && Path::new(rel_path)
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)));
    if !inside {
        let resp = "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        let _ = stream.write_all(resp.as_bytes());
        return;
    }

    let target_file = dir.join(rel_path);
    if !target_file.is_file() {
        let resp = "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        let _ = stream.write_all(resp.as_bytes());
        return;
    }

    if rel_path == "index.html" {
        // Before it is read: a build that lands meanwhile is still told
        let now = build.generation.load(Ordering::SeqCst);
        build.given.store(now, Ordering::SeqCst);
    }
    let Ok(bytes) = std::fs::read(&target_file) else {
        let resp =
            "HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        let _ = stream.write_all(resp.as_bytes());
        return;
    };

    let mime = content_type(&target_file);
    let header = format!(
        "HTTP/1.1 200 OK\r\n\
Content-Type: {mime}\r\n\
Content-Length: {}\r\n\
Cache-Control: no-store\r\n\
Cross-Origin-Embedder-Policy: require-corp\r\n\
Cross-Origin-Opener-Policy: same-origin\r\n\
Connection: close\r\n\
\r\n",
        bytes.len()
    );
    let _ = stream.write_all(header.as_bytes());
    if method == "GET" {
        let _ = stream.write_all(&bytes);
    }
}

#[note("web-run-webserver")]
pub struct WebServer {
    port: u16,
    running: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    /// Shared with every request thread, and with whoever rebuilds (#155).
    build: Arc<BuildState>,
}

impl WebServer {
    #[note("web-run-webserver-start")]
    pub fn start(dir: PathBuf) -> std::io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        let running = Arc::new(AtomicBool::new(true));
        let running_clone = Arc::clone(&running);
        let build = Arc::new(BuildState::default());
        let build_clone = Arc::clone(&build);

        let thread = spawn(move || {
            while running_clone.load(Ordering::SeqCst) {
                let Ok((stream, _)) = listener.accept() else {
                    continue;
                };
                if !running_clone.load(Ordering::SeqCst) {
                    break;
                }
                let dir_clone = dir.clone();
                let build_for_request = Arc::clone(&build_clone);
                spawn(move || {
                    handle_connection(stream, &dir_clone, &build_for_request);
                });
            }
        });

        Ok(Self {
            port,
            running,
            thread: Some(thread),
            build,
        })
    }

    /// **Says a rebuild has begun**, so the page writes it in its title.
    #[note("web-run-webserver-building")]
    pub fn building(&self) {
        self.build.building.store(true, Ordering::SeqCst);
    }

    /// **Says a new build is on disk**, which makes the page reload itself.
    ///
    /// The generation is what the page compares against: it does not matter
    /// what the number is, only that it changed since the page asked.
    #[note("web-run-webserver-rebuilt")]
    pub fn rebuilt(&self) {
        self.build.building.store(false, Ordering::SeqCst);
        self.build.generation.fetch_add(1, Ordering::SeqCst);
    }

    /// **Says the build that was running came to nothing**: the page keeps the
    /// one it has, and goes back to waiting for the next.
    #[note("web-run-webserver-gave-up")]
    pub fn gave_up(&self) {
        self.build.building.store(false, Ordering::SeqCst);
    }

    #[note("web-run-webserver-url")]
    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}/", self.port)
    }
}

impl Drop for WebServer {
    fn drop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        let _ = TcpStream::connect(format!("127.0.0.1:{}", self.port));
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// The packaging task's answer: the served folder and the package, or cargo's error.
type Packaged = Result<(PathBuf, String), String>;

/// The Run card of a browser Run, written by the task and read by the
/// window (#159).
///
/// Shared and not sent through the task's progress channel because that
/// channel carries one answer per frame: cargo writes its lines faster than
/// the window draws, and a card fed from a channel that collapses would
/// count the crates wrong. Here nothing is dropped, and the window reads
/// whatever the truth is when it draws.
type Card = std::sync::Arc<std::sync::Mutex<crate::build_progress::BuildProgress>>;

/// Changes the card, through a panic in another thread if need be.
///
/// A poisoned lock means some other step panicked while holding it. The
/// card is a progress report: losing the rest of it, and with it the
/// person's only sight of what the Run is doing, is a worse answer than
/// writing to a card whose last line may be odd.
fn write_card(card: &Card, change: impl FnOnce(&mut crate::build_progress::BuildProgress)) {
    change(&mut card.lock().unwrap_or_else(|e| e.into_inner()));
    // The window draws when it is woken. Writing the card without waking it
    // would leave the card right and the screen a minute behind -- the
    // desktop build wakes once per cargo line through its reporter, and this
    // is the same cost by the same measure.
    crawrad_os::tasks::wake();
}

/// The card as it stands.
fn read_card(card: &Card) -> crate::build_progress::BuildProgress {
    card.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

#[note("web-run-webrun")]
#[derive(Default)]
pub struct WebRun {
    tasks: crawrad_os::tasks::TaskManager<Packaged>,
    server: Option<WebServer>,
    pub target: TargetGate,
    card: Option<Card>,
    /// When the Run was clicked, which is what the card's clock counts.
    started: Option<std::time::Instant>,
    /// The rebuild in flight, when one is (#155).
    ///
    /// By id and not by kind: a finished task has already left the manager's
    /// list by the time its event is drained, so the kind cannot be asked
    /// for afterwards. The id is what survives.
    rebuilding: Option<crawrad_os::tasks::TaskId>,
}

impl WebRun {
    /// **Builds again into the folder already being served**, and tells the
    /// page (#155).
    ///
    /// Not a new server: the page is at a port it was given, and replacing
    /// the server would move the page out from under itself. The folder
    /// stays, the bytes in it change, and the page is told to ask for them
    /// again.
    ///
    /// `None` when nothing is being served, which is the honest answer to
    /// "reload the page" when there is no page.
    #[note("web-run-webrun-rebuild")]
    pub fn rebuild(&mut self, root: &Path, package: &str) -> Option<String> {
        let server = self.server.as_ref()?;
        server.building();
        let (root, owned) = (root.to_path_buf(), package.to_string());
        let id = self.tasks.spawn("web-rebuild", move |reporter| {
            let built = build_package(&root, &owned).map(|dir| (dir, owned.clone()));
            reporter.done(built);
        });
        self.rebuilding = Some(id);
        Some(format!("rebuilding {package} for the page"))
    }

    #[note("web-run-webrun-start")]
    pub fn start(&mut self, root: &Path, package: &str) -> String {
        let (root, owned) = (root.to_path_buf(), package.to_string());
        let (missing, install) = (self.target.missing, self.target.install);
        let card: Card = std::sync::Arc::new(std::sync::Mutex::new(
            crate::build_progress::BuildProgress::new(
                "Running",
                package,
                &format!("cargo build --target {WEB_TARGET} --release -p {package}"),
            ),
        ));
        self.card = Some(std::sync::Arc::clone(&card));
        self.started = Some(std::time::Instant::now());
        self.tasks.spawn("web-run", move |reporter| {
            let say = |action: &str, what: &str| write_card(&card, |c| c.stage(action, what));
            // A browser build needs a target the machine may not have, and
            // being told to go and run rustup by hand is not an answer a RAD
            // IDE gives (#158). The Run click installs it.
            if missing(WEB_TARGET) {
                say("Installing", &format!("the {WEB_TARGET} target"));
                reporter.progress(format!("installing the {WEB_TARGET} target…"));
                let mut watch = |line: &str| write_card(&card, |c| c.append_log_line(line));
                if let Err(why) = install(WEB_TARGET, &mut watch) {
                    write_card(&card, |c| c.append_log_line(why.clone()));
                    reporter.done(Err(why));
                    return;
                }
            }
            reporter.progress(format!("building {owned} for the browser…"));
            let built = build_package_watched(&root, &owned, &mut |step| match step {
                Step::Stage { action, what } => say(action, what),
                Step::Cargo { pipe, line } => write_card(&card, |c| c.feed(pipe, line)),
            });
            if let Err(ref why) = built {
                write_card(&card, |c| c.append_log_line(why.clone()));
            }
            reporter.done(built.map(|dir| (dir, owned)));
        });
        format!("building {package} for the browser…")
    }

    /// The Run card as it stands, for the window to draw.
    #[note("web-run-webrun-card")]
    pub fn card(&self) -> Option<crate::build_progress::BuildProgress> {
        let card = self.card.as_ref()?;
        Some(read_card(card))
    }

    #[note("web-run-webrun-pump")]
    pub fn pump(&mut self) -> Option<(String, Option<String>)> {
        let mut answer = None;
        for (id, event) in self.tasks.drain() {
            // A REBUILD lands in the folder that is already being served:
            // the page is told, and the server stays where it is.
            if self.rebuilding == Some(id) {
                answer = Some(match event {
                    crawrad_os::tasks::TaskEvent::Progress(text) => (text, None),
                    crawrad_os::tasks::TaskEvent::Done(Ok((_, package))) => {
                        self.rebuilding = None;
                        if let Some(server) = self.server.as_ref() {
                            server.rebuilt();
                        }
                        (format!("rebuilt — {package} reloaded in the browser"), None)
                    }
                    crawrad_os::tasks::TaskEvent::Done(Err(e))
                    | crawrad_os::tasks::TaskEvent::Failed(e) => {
                        self.rebuilding = None;
                        if let Some(server) = self.server.as_ref() {
                            server.gave_up();
                        }
                        // The page keeps the build it has. A page replaced by
                        // an error message is a page the person cannot go
                        // back to while they fix the error.
                        (format!("rebuild failed: {e}"), None)
                    }
                });
                continue;
            }
            let served = match event {
                crawrad_os::tasks::TaskEvent::Done(Ok((dir, package))) => WebServer::start(dir)
                    .map(|s| (s, package))
                    .map_err(|e| e.to_string()),
                crawrad_os::tasks::TaskEvent::Done(Err(e))
                | crawrad_os::tasks::TaskEvent::Failed(e) => Err(e),
                // The install step can take half a minute. A status line that
                // still says "building" while rustup downloads a target is
                // the same lie in a smaller place.
                crawrad_os::tasks::TaskEvent::Progress(text) => {
                    answer = Some((text, None));
                    continue;
                }
            };
            answer = Some(match served {
                Ok((server, package)) => {
                    let url = server.url();
                    self.end_card(true, &format!("Serving at {url}"));
                    // Replacing the server stops the one a previous Run left up.
                    self.server = Some(server);
                    (
                        format!("built — {package} running in the browser at {url}"),
                        Some(url),
                    )
                }
                Err(e) => {
                    self.end_card(false, &e);
                    (format!("web build failed: {e}"), None)
                }
            });
        }
        answer
    }

    /// Closes the Run card: the last line, and whether it worked.
    ///
    /// The elapsed time is the Run's own, measured from the click, and not
    /// the build's: the install and the packaging are part of what the
    /// person waited for.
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

    #[note("web-run-webrun-serving")]
    pub fn serving(&self) -> bool {
        self.server.is_some()
    }

    #[note("web-run-webrun-stop")]
    pub fn stop(&mut self) -> bool {
        self.server.take().is_some()
    }
}

#[cfg(test)]
#[path = "test/web_run/test.rs"]
mod test;
