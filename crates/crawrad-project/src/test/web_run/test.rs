use super::*;
use std::io::{Read, Write};
use std::net::TcpStream;

fn send_request(url: &str, path: &str) -> String {
    let addr = url.trim_start_matches("http://").trim_end_matches('/');
    let mut stream = TcpStream::connect(addr).expect("connect to test server");
    let req = format!("GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n");
    stream.write_all(req.as_bytes()).expect("write request");
    let mut response = String::new();
    stream.read_to_string(&mut response).expect("read response");
    response
}

#[test]
fn index_html_names_wasm_target() {
    let html = index_html("my_app", true);
    assert!(html.contains("<title>my_app</title>"));
    assert!(html.contains("fetch_and_instantiate_wasm('./my_app.wasm')"));
}

/// A request comes in pieces, and a browser sends the cookies of every program that ran on
/// this address: answered before the end, the connection is cut and the page stays blank.
#[test]
fn a_request_is_read_to_its_end_before_the_answer() {
    let dir = std::env::temp_dir().join(format!("crawrad-test-pieces-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let page = "a page ".repeat(100_000);
    std::fs::write(dir.join("index.html"), &page).expect("a page");
    let server = WebServer::start(dir.clone()).expect("server starts");
    let url = server.url();
    let addr = url.trim_start_matches("http://").trim_end_matches('/');

    let cookies = format!("Cookie: {}\r\n", "c".repeat(20_000));
    for pieces in [
        vec![
            "GET ",
            "/index.html",
            " HTTP/1.1\r\n",
            "Host: x\r\n\r",
            "\n",
        ],
        vec!["GET /index.html HTTP/1.1\r\n", &cookies, "\r\n"],
    ] {
        let mut stream = TcpStream::connect(addr).expect("connect to test server");
        for piece in pieces {
            stream.write_all(piece.as_bytes()).expect("write a piece");
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        let mut answer = String::new();
        stream
            .read_to_string(&mut answer)
            .expect("the whole answer");
        assert!(answer.starts_with("HTTP/1.1 200 OK"), "{}", &answer[..40]);
        assert!(answer.ends_with(&page));
    }
    drop(server);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn server_responses_and_security_headers() {
    let dir = std::env::temp_dir().join(format!("crawrad-test-server-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    std::fs::write(dir.join("index.html"), "<h1>Hello</h1>").unwrap();
    std::fs::write(dir.join("x.wasm"), [0x00, 0x61, 0x73, 0x6d]).unwrap();

    let server = WebServer::start(dir.clone()).expect("server starts");
    let url = server.url();

    // 1. GET /index.html
    let res_html = send_request(&url, "/index.html");
    assert!(res_html.starts_with("HTTP/1.1 200 OK"));
    assert!(res_html.contains("Content-Type: text/html"));
    assert!(res_html.contains("Cross-Origin-Embedder-Policy: require-corp"));
    assert!(res_html.contains("Cross-Origin-Opener-Policy: same-origin"));
    assert!(res_html.contains("<h1>Hello</h1>"));

    // 2. GET /x.wasm
    let res_wasm = send_request(&url, "/x.wasm");
    assert!(res_wasm.starts_with("HTTP/1.1 200 OK"));
    assert!(res_wasm.contains("Content-Type: application/wasm"));

    // 3. GET /missing
    let res_missing = send_request(&url, "/missing");
    assert!(res_missing.starts_with("HTTP/1.1 404 Not Found"));

    // 4. GET /../secret refused
    let res_parent = send_request(&url, "/../secret");
    assert!(res_parent.starts_with("HTTP/1.1 403 Forbidden"));

    // 5. An absolute path would make `join` drop the served folder.
    for escape in ["/C:/Windows/win.ini", "/a/../../secret", "/a\\..\\secret"] {
        let res = send_request(&url, escape);
        assert!(res.starts_with("HTTP/1.1 403 Forbidden"), "{escape}: {res}");
    }

    drop(server);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn web_run_reports_a_failed_package_and_has_nothing_to_stop() {
    let mut run = WebRun::default();
    let dir = std::env::temp_dir().join(format!(
        "crawrad-test-web-run-missing-{}",
        std::process::id()
    ));
    // The target is NOT asked about on this machine: a unit test that
    // downloads fifteen megabytes is a unit test that fails on an aeroplane.
    run.target.missing = |_| false;
    run.target.install = |_, _| panic!("nothing should be installed when nothing is missing");
    assert_eq!(run.start(&dir, "demo"), "building demo for the browser…");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let answer = loop {
        // Progress lines come through now, so the verdict is the one that
        // ends the run, not simply the first thing said.
        if let Some(answer) = run.pump()
            && !answer.0.starts_with("building ")
        {
            break answer;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the packaging never ended"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    assert!(answer.0.starts_with("web build failed: "), "{answer:?}");
    assert_eq!(answer.1, None);
    assert!(!run.stop());
}

#[test]
fn is_web_member_reads_the_member_manifest() {
    let dir = std::env::temp_dir().join(format!("crawrad-web-member-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let manifest = dir.join("Cargo.toml");
    std::fs::write(
        &manifest,
        "[package]\nname = \"w\"\n\n[package.metadata.crawrad]\nplatform = \"web\"\n",
    )
    .unwrap();
    assert!(super::is_web_member(&dir));
    std::fs::write(&manifest, "[package]\nname = \"d\"\n").unwrap();
    assert!(!super::is_web_member(&dir));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Written by the stubs below, which are `fn` and so cannot capture.
static INSTALLED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static LET_THE_INSTALL_FINISH: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

#[test]
fn a_missing_browser_target_is_installed_by_the_run_click_and_said_out_loud() {
    use std::sync::atomic::Ordering::SeqCst;

    INSTALLED.store(0, SeqCst);
    LET_THE_INSTALL_FINISH.store(false, SeqCst);
    let mut run = WebRun::default();
    run.target.missing = |triple| triple == "wasm32-unknown-unknown";
    // Holds the task where a real rustup would be, downloading. Without this
    // the stub returns in microseconds, every event lands in one `drain`, and
    // the line the person reads is only ever overwritten -- which is a fact
    // about the test, not about the product.
    run.target.install = |_, _| {
        INSTALLED.fetch_add(1, SeqCst);
        while !LET_THE_INSTALL_FINISH.load(SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        Ok(())
    };
    let dir = std::env::temp_dir().join(format!(
        "crawrad-test-web-run-install-{}",
        std::process::id()
    ));
    run.start(&dir, "demo");

    // What the person reads while rustup works. Before #158 the status line
    // said "building" for the whole download, and the build then failed with
    // `error[E0463]: can't find crate for 'std'`.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    loop {
        if let Some((line, _)) = run.pump() {
            assert_eq!(line, "installing the wasm32-unknown-unknown target…");
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the install was never announced"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    // It is announced just before it begins.
    while INSTALLED.load(SeqCst) == 0 {
        assert!(
            std::time::Instant::now() < deadline,
            "announced and never begun"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }

    // And the run goes on by itself once the install is done.
    LET_THE_INSTALL_FINISH.store(true, SeqCst);
    let ended = loop {
        if let Some((line, _)) = run.pump()
            && (line.starts_with("web build failed: ") || line.starts_with("built — "))
        {
            break line;
        }
        assert!(std::time::Instant::now() < deadline, "the run never ended");
        std::thread::sleep(std::time::Duration::from_millis(10));
    };
    assert!(ended.starts_with("web build failed: "), "{ended}");
    assert_eq!(
        INSTALLED.load(SeqCst),
        1,
        "the target was not installed exactly once"
    );
}

#[test]
fn an_install_that_fails_ends_the_run_with_rustups_own_words() {
    let mut run = WebRun::default();
    run.target.missing = |_| true;
    run.target.install = |_, _| Err("rustup: could not download the target".to_string());
    run.start(std::path::Path::new("."), "demo");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let answer = loop {
        if let Some(answer) = run.pump()
            && !answer.0.starts_with("installing ")
        {
            break answer;
        }
        assert!(std::time::Instant::now() < deadline, "the run never ended");
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    // And it does NOT go on to build: a build without the target is the
    // error this whole path exists to avoid.
    assert_eq!(
        answer.0,
        "web build failed: rustup: could not download the target"
    );
}

#[test]
fn the_missing_target_is_explained_and_everything_else_is_the_compilers_own_words() {
    let refusal = "error[E0463]: can't find crate for `std`\n  \
         = help: consider downloading the target with `rustup target add wasm32-unknown-unknown`\n";
    let said = super::explain_failure(refusal);
    assert!(
        said.starts_with("this machine has no wasm32-unknown-unknown target"),
        "{said}"
    );
    assert!(
        said.contains("rustup target add wasm32-unknown-unknown"),
        "{said}"
    );
    // The compiler's own text is still there: whoever has to debug it keeps it.
    assert!(said.contains("E0463"), "{said}");

    let mine = "error[E0308]: mismatched types\n --> src/main.rs:4:20\n";
    assert_eq!(
        super::explain_failure(mine),
        mine,
        "a real error is not rephrased"
    );
}

#[test]
fn a_program_with_a_database_says_so_before_it_is_built_for_the_browser() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = crawrad_codegen::check::registry_with_workspace_components(&root);
    let why = |example: &str| super::no_database(&root.join("examples").join(example), &catalog);

    let said = why("data/contacts/contacts").expect("the contacts are in a database");
    assert!(
        said.starts_with("this program does not run in a browser"),
        "{said}"
    );
    for named in ["SqliteProvider", "form_main.crawform", "a database file"] {
        assert!(said.contains(named), "{named}: {said}");
    }
    assert_eq!(why("web/web-greeter/web_greeter"), None);
}

/// Written by the card test's stubs, which run beside the others.
static CARD_INSTALLED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static LET_THE_CARD_INSTALL_FINISH: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

#[test]
fn the_card_names_every_step_the_person_waited_for() {
    use std::sync::atomic::Ordering::SeqCst;

    // The card used to say `Running demo…` for the whole trip, because
    // everything it knew came from cargo and three of the four steps are not
    // cargo at all (#159).
    CARD_INSTALLED.store(0, SeqCst);
    LET_THE_CARD_INSTALL_FINISH.store(false, SeqCst);
    let mut run = WebRun::default();
    assert!(run.card().is_none(), "no Run, no card");
    run.target.missing = |_| true;
    run.target.install = |_, _| {
        CARD_INSTALLED.fetch_add(1, SeqCst);
        while !LET_THE_CARD_INSTALL_FINISH.load(SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        Ok(())
    };
    let dir =
        std::env::temp_dir().join(format!("crawrad-test-web-run-card-{}", std::process::id()));
    run.start(&dir, "demo");

    // While rustup works, the card says so -- and it is read from the task's
    // own card, not from a channel that keeps only the last message.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    loop {
        let card = run.card().expect("the Run made a card");
        if card
            .headline()
            .ends_with("Installing the wasm32-unknown-unknown target")
        {
            assert!(card.is_running());
            assert!(
                card.headline().starts_with("Running demo"),
                "{}",
                card.headline()
            );
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the card never named the install: {}",
            card.headline()
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    LET_THE_CARD_INSTALL_FINISH.store(true, SeqCst);

    // The Run ends in a folder that is not a Cargo project, so it fails --
    // and the card is CLOSED, which is what stops the window from drawing a
    // progress bar for ever.
    let ended = loop {
        if let Some((line, _)) = run.pump()
            && line.starts_with("web build failed: ")
        {
            break line;
        }
        assert!(std::time::Instant::now() < deadline, "the run never ended");
        std::thread::sleep(std::time::Duration::from_millis(10));
    };
    let card = run.card().expect("the card outlives the Run");
    assert!(!card.is_running(), "{}", card.headline());
    assert_eq!(card.headline(), "Running demo failed");
    assert!(run.card().is_none(), "it is told once");

    // The reason is in the log, where the Output chip reads it.
    let log = card.log_text();
    assert!(
        log.contains("Installing the wasm32-unknown-unknown target"),
        "{log}"
    );
    assert!(
        log.contains(ended.trim_start_matches("web build failed: ")),
        "{log}"
    );
}

// ---------------------------------------------------------------------------
// Publishing as a plain folder (#156)
// ---------------------------------------------------------------------------

fn publish_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("crawrad-publish-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// **A folder that is not ours is refused, and nothing in it is touched.**
///
/// This is the whole reason the marker exists. A publisher that clears
/// whatever folder it is pointed at is one typo away from taking somebody's
/// work.
#[test]
fn a_folder_that_is_not_ours_is_refused_with_everything_still_in_it() {
    let dir = publish_dir("not-ours");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a-year-of-work.txt"), "mine").unwrap();

    let why = super::clear_destination(&dir).expect_err("somebody else's folder");
    assert!(
        why.contains("did not publish"),
        "it said something else: {why}"
    );
    assert!(
        dir.join("a-year-of-work.txt").is_file(),
        "it deleted a file it had refused to take"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// **A folder we published before is emptied**, so the second build does not
/// land on top of the first.
#[test]
fn a_folder_we_published_before_is_emptied() {
    let dir = publish_dir("ours");
    std::fs::create_dir_all(dir.join("old_pkg")).unwrap();
    std::fs::write(dir.join(super::PUBLISH_MARKER), "crawrad web publish\n").unwrap();
    std::fs::write(dir.join("stale.wasm"), "old bytes").unwrap();

    super::clear_destination(&dir).expect("ours to empty");

    assert!(
        !dir.join("stale.wasm").exists(),
        "a stale artifact survived into the new page"
    );
    assert!(!dir.join("old_pkg").exists(), "an old folder survived");

    let _ = std::fs::remove_dir_all(&dir);
}

/// **A publish that fails in the middle leaves the last one whole**, and the next goes in.
#[test]
fn a_publish_that_fails_leaves_the_last_one() {
    let dir = publish_dir("half");
    let page = |dir: &Path| std::fs::read_to_string(dir.join("page.txt")).ok();
    let fill = |text: &'static str| {
        move |fresh: &Path| {
            std::fs::create_dir_all(fresh.join("lib")).unwrap();
            std::fs::write(fresh.join("lib").join("a.js"), text).unwrap();
            std::fs::write(fresh.join("page.txt"), text).map_err(|e| e.to_string())
        }
    };
    super::replace_destination(&dir, fill("first")).unwrap();
    assert_eq!(page(&dir).as_deref(), Some("first"));

    let full = super::replace_destination(&dir, |fresh| {
        fill("half")(fresh)?;
        Err::<(), _>("there is no space left".to_string())
    });
    assert_eq!(full.unwrap_err(), "there is no space left");
    assert_eq!(page(&dir).as_deref(), Some("first"), "the last good one");
    let mut fresh = dir.as_os_str().to_os_string();
    fresh.push(".new");
    let fresh = std::path::PathBuf::from(fresh);
    assert!(!fresh.exists(), "half a publish was left behind");

    // A computer that stopped in the middle leaves the folder, and it is known as ours
    std::fs::create_dir_all(&fresh).unwrap();
    std::fs::write(fresh.join(super::PUBLISH_MARKER), "").unwrap();
    std::fs::write(fresh.join("junk"), "").unwrap();
    super::replace_destination(&dir, fill("second")).unwrap();
    assert_eq!(page(&dir).as_deref(), Some("second"));
    assert!(dir.join("lib").join("a.js").is_file());
    assert!(!dir.join("junk").exists() && !fresh.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// An empty folder, and one that was never there, are both ready as they are.
#[test]
fn an_empty_folder_and_a_missing_one_are_both_ready() {
    let missing = publish_dir("missing");
    super::clear_destination(&missing).expect("a folder nobody made yet");
    assert!(!missing.exists(), "it created the folder too early");

    let empty = publish_dir("empty");
    std::fs::create_dir_all(&empty).unwrap();
    super::clear_destination(&empty).expect("an empty folder has nothing to lose");
    assert!(empty.is_dir(), "it removed an empty folder it was given");

    let _ = std::fs::remove_dir_all(&empty);
}

/// A path that is a FILE is refused in words, not with a copy over it.
#[test]
fn a_file_is_not_a_folder_to_publish_into() {
    let dir = publish_dir("file");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("page.html");
    std::fs::write(&file, "<html></html>").unwrap();

    let why = super::clear_destination(&file).expect_err("a file is not a folder");
    assert!(why.contains("is a file"), "it said something else: {why}");
    assert!(file.is_file(), "it took the file anyway");

    let _ = std::fs::remove_dir_all(&dir);
}

/// **The served page watches; the published page must not** (#155).
///
/// `auto_reload.js` long-polls `/$watch`, and treats an error as the server
/// having gone away: it reloads the page 500 ms later, and then again, for
/// ever. On a static host there is no `/$watch` and never will be, so a
/// published page carrying that script is a page that flickers on somebody
/// else's site until they close the tab.
#[test]
fn only_the_served_page_watches_for_a_new_build() {
    let served = index_html("my_app", true);
    assert!(
        served.contains("auto_reload.js"),
        "the served page does not watch, so a rebuild would not reach it"
    );

    let published = index_html("my_app", false);
    assert!(
        !published.contains("auto_reload.js"),
        "a published page would reload itself for ever on a static host"
    );
    // And it is the same page otherwise: one line apart, not two documents.
    assert!(published.contains("my_app.wasm") && published.contains("full_canvas"));
}

/// **The page's long poll is answered when a new build lands** (#155).
///
/// `auto_reload.js` holds a request open and reloads on `file_change`. The
/// contract is the script's, not ours — it ships with Makepad and we copy
/// it into the page — so this drives it exactly as the browser would.
#[test]
fn the_watch_request_waits_and_then_says_the_page_may_reload() {
    let dir = std::env::temp_dir().join(format!("crawrad-watch-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("index.html"), "<h1>page</h1>").unwrap();

    let server = WebServer::start(dir.clone()).expect("a server on a free port");
    let url = server.url();

    // The page asks and waits; the IDE finishes a build meanwhile.
    let asking = std::thread::spawn({
        let url = url.clone();
        move || send_request(&url, "/$watch?12345")
    });
    std::thread::sleep(std::time::Duration::from_millis(250));
    server.rebuilt();
    let answer = asking.join().expect("the watch request came back");

    assert!(answer.starts_with("HTTP/1.1 200"), "it said: {answer}");
    assert!(
        answer.contains("\"type\":\"file_change\""),
        "the page was not told to reload: {answer}"
    );

    // The page reloaded. And while a build is RUNNING it is told so instead,
    // which is what puts "Rebuilding application..." in the tab.
    send_request(&url, "/");
    server.building();
    let said = send_request(&url, "/$watch?999");
    assert!(
        said.contains("\"type\":\"build_start\""),
        "the page was not told a build had begun: {said}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// **A build that lands while the page is between two questions is not lost.** The page was
/// told of a build running, and asks again right after: a build that ended in that instant
/// was the one it already had, for the server, and the tab said "Rebuilding" for ever.
#[test]
fn a_build_that_lands_between_two_questions_still_reloads_the_page() {
    let dir = std::env::temp_dir().join(format!("crawrad-between-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("index.html"), "<h1>page</h1>").unwrap();
    let server = WebServer::start(dir.clone()).expect("a server on a free port");
    let url = server.url();
    assert!(send_request(&url, "/").contains("Cache-Control: no-store"));

    server.building();
    let asked = std::time::Instant::now();
    assert!(send_request(&url, "/$watch?1").contains("build_start"));
    let waited = asked.elapsed();
    assert!(waited.as_millis() >= 400, "asked with no pause: {waited:?}");

    server.rebuilt();
    assert!(send_request(&url, "/$watch?2").contains("file_change"));

    // The page that reloaded has the new build, and one that failed is not another
    send_request(&url, "/");
    server.building();
    server.gave_up();
    let (told, hears) = std::sync::mpsc::channel();
    std::thread::spawn(move || told.send(send_request(&url, "/$watch?3")));
    let quiet = hears.recv_timeout(std::time::Duration::from_secs(1));
    assert!(quiet.is_err(), "told of nothing new: {quiet:?}");
    server.rebuilt();
    let answer = hears.recv().expect("the page is told of the next build");
    assert!(answer.contains("file_change"), "{answer}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// rust-analyzer holds every folder it watches, and Windows moves no folder that has one
/// held inside: the second publish was refused with the IDE's own server running (#559).
#[cfg(windows)]
#[test]
fn a_watched_folder_is_emptied_and_one_with_a_file_in_use_is_left_whole() {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = std::env::temp_dir().join(format!("crawrad_watched_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let inside = dir.join("app").join("resources");
    std::fs::create_dir_all(&inside).unwrap();
    std::fs::write(dir.join(super::PUBLISH_MARKER), "x").unwrap();
    std::fs::write(inside.join("a.ttf"), "x").unwrap();
    // FILE_FLAG_BACKUP_SEMANTICS: what it takes to open a folder.
    let watched = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(0x0200_0000)
        .open(&inside)
        .unwrap();

    // A program that runs shares its file for reading and for nothing else.
    let running = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(inside.join("a.ttf"))
        .unwrap();
    let why = super::clear_destination(&dir).expect_err("a file of it is in use");
    assert!(why.contains("Close what is open"), "{why}");
    assert!(inside.join("a.ttf").is_file() && dir.join(super::PUBLISH_MARKER).is_file());

    drop(running);
    super::clear_destination(&dir).expect("only watched");
    assert!(!dir.join("app").exists() && !dir.join(super::PUBLISH_MARKER).exists());
    drop(watched);
    let _ = std::fs::remove_dir_all(&dir);
}
