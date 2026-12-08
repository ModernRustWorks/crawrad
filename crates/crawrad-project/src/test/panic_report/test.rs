use super::*;

fn root() -> PathBuf {
    PathBuf::from(r"C:\work\calc")
}

#[test]
fn the_current_shape_gives_the_spot_and_the_message() {
    let err = "thread 'main' panicked at src\\form_main.rs:42:9:\n\
               attempt to divide by zero\n\
               note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n";
    let p = find_panics(err, &root());
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].thread, "main");
    assert_eq!(p[0].message, "attempt to divide by zero");
    assert_eq!(p[0].spot.label(), "src\\form_main.rs:42:9");
    assert!(p[0].frames.is_empty());
}

#[test]
fn a_message_over_several_lines_is_kept_whole() {
    let err = "thread 'worker' panicked at calc/src/main.rs:7:5:\n\
               assertion `left == right` failed\n  left: 1\n right: 2\n\
               note: run with `RUST_BACKTRACE=1`\n";
    let p = &find_panics(err, &root())[0];
    assert_eq!(p.thread, "worker");
    assert_eq!(
        p.message,
        "assertion `left == right` failed\n  left: 1\n right: 2"
    );
    assert_eq!((p.spot.line, p.spot.column), (7, 5));
}

#[test]
fn the_older_shape_is_read_too() {
    let err = "thread 'main' panicked at 'index out of bounds: the len is 3 but the index is 9', src/grid.rs:88:17\n";
    let p = &find_panics(err, &root())[0];
    assert_eq!(
        p.message,
        "index out of bounds: the len is 3 but the index is 9"
    );
    assert_eq!(p.spot.file, "src/grid.rs");
    assert_eq!(p.spot.line, 88);
}

/// The names of one group's frames, in the backtrace's order.
fn group(p: &PanicSite, origin: FrameOrigin) -> Vec<&str> {
    p.frames_of(origin)
        .into_iter()
        .map(|(_, f)| f.function.as_str())
        .collect()
}

#[test]
fn every_frame_is_kept_and_each_one_knows_whose_it_is() {
    let err = "thread 'main' panicked at src/form_main.rs:42:9:\n\
attempt to divide by zero\n\
stack backtrace:\n\
   0: std::panicking::begin_panic_handler\n\
             at /rustc/abc123/library/std/src/panicking.rs:665:5\n\
   1: core::panicking::panic_const::panic_const_div_by_zero\n\
             at /rustc/abc123/library/core/src/panicking.rs:178:9\n\
   2: calc::form_main::FormMain::divide\n\
             at .\\src\\form_main.rs:42:9\n\
   3: makepad_widgets::button::Button::handle_event\n\
             at C:\\Users\\a\\.cargo\\registry\\src\\index.crates.io-1\\makepad-widgets-1.0.0\\src\\button.rs:300:1\n\
   4: calc::form_main::FormMain::on_click\n\
             at C:\\work\\calc\\src\\form_main.rs:30:13\n\
   5: main\n\
note: Some details are omitted.\n";
    let p = &find_panics(err, &root())[0];
    // Theirs leads the list, in the order the trace gave them.
    assert_eq!(
        group(p, FrameOrigin::Theirs),
        [
            "calc::form_main::FormMain::divide",
            "calc::form_main::FormMain::on_click"
        ]
    );
    // And the libraries are KEPT. They used to be dropped, and with them the
    // answer to "why was my code called at all" -- here, a Makepad button.
    assert_eq!(
        group(p, FrameOrigin::Elsewhere),
        [
            "std::panicking::begin_panic_handler",
            "core::panicking::panic_const::panic_const_div_by_zero",
            "makepad_widgets::button::Button::handle_event",
        ]
    );
    // `5: main` closes the trace with no `at` line under it.
    assert_eq!(group(p, FrameOrigin::Unplaced), ["main"]);
    // The first frame that is theirs is what the panel shows beside the
    // thread; the first frame of all is a panic handler, which says nothing.
    assert_eq!(
        p.theirs_first().map(|f| f.function.as_str()),
        Some("calc::form_main::FormMain::divide")
    );
    assert_eq!(
        p.frames_of(FrameOrigin::Theirs)[1]
            .1
            .spot
            .as_ref()
            .unwrap()
            .line,
        30
    );
}

#[test]
fn a_line_of_the_apps_own_output_is_not_a_frame() {
    // A named frame counts now, so the backtrace SECTION has to be
    // respected: this app logs `3: starting` after it panics, and that line
    // reads exactly like a frame.
    let err = "thread 'main' panicked at src/a.rs:1:1:\n\
boom\n\
stack backtrace:\n\
   0: calc::a::go\n\
             at src/a.rs:1:1\n\
note: Some details are omitted.\n\
   3: starting the retry\n\
   4: done\n";
    let p = &find_panics(err, &root())[0];
    assert_eq!(group(p, FrameOrigin::Theirs), ["calc::a::go"]);
    assert_eq!(p.frames.len(), 1, "{:#?}", p.frames);
}

#[test]
fn two_panics_are_two_sites_and_noise_is_ignored() {
    let err = "starting\nthread 'a' panicked at src/a.rs:1:1:\nboom\n\nthread 'b' panicked at src/b.rs:2:2:\nbang\nbye\n";
    let p = find_panics(err, &root());
    assert_eq!(p.len(), 2);
    assert_eq!(
        (p[0].message.as_str(), p[1].message.as_str()),
        ("boom", "bang\nbye")
    );
    assert!(find_panics("all good\nerror: not a panic at all\n", &root()).is_empty());
}

#[test]
fn a_spot_resolves_under_the_root_or_the_member() {
    let dir = std::env::temp_dir().join(format!("crawrad-panic-{}", std::process::id()));
    let member = dir.join("calc");
    std::fs::create_dir_all(member.join("src")).unwrap();
    std::fs::write(member.join("src").join("main.rs"), "fn main() {}").unwrap();
    let spot = |file: &str| SourceSpot {
        file: file.into(),
        line: 1,
        column: 1,
    };
    let in_member = member.join("src").join("main.rs");
    assert_eq!(
        spot("calc/src/main.rs").resolve(&dir, &member),
        Some(in_member.clone())
    );
    assert_eq!(
        spot("src/main.rs").resolve(&dir, &member),
        Some(in_member.clone())
    );
    assert_eq!(
        spot(&in_member.display().to_string()).resolve(&dir, &member),
        Some(in_member)
    );
    assert_eq!(spot("src/gone.rs").resolve(&dir, &member), None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_headline_carries_the_first_line_and_the_spot() {
    let err = "thread 'main' panicked at src/a.rs:4:2:\nfirst\nsecond\n";
    assert_eq!(
        find_panics(err, &root())[0].headline("calc"),
        "calc panicked: first — src/a.rs:4:2"
    );
}

/// What a Makepad app really wrote (11/11/2026): the thread id after the name,
/// frames with no column, the designer's generated frames, and the echo panic
/// of an `extern` callback that cannot unwind.
const REAL: &str = include_str!("real_abort.txt");

#[test]
fn a_real_abort_gives_one_panic_with_its_frames_sorted_by_whose_they_are() {
    let p = find_panics(REAL, &root());
    assert_eq!(p.len(), 1, "{p:#?}");
    assert_eq!(p[0].message, "attempt to divide by zero");
    assert_eq!((p[0].spot.line, p[0].spot.column), (13, 21));
    assert_eq!(
        group(&p[0], FrameOrigin::Theirs),
        ["meu_app::form_main_designer::FormMain::btn_ok_click"]
    );
    let spot = p[0].frames_of(FrameOrigin::Theirs)[0]
        .1
        .spot
        .as_ref()
        .unwrap();
    assert_eq!((spot.line, spot.column), (13, 1));
    // Three toolchain frames and two from Makepad's own crates.
    assert_eq!(group(&p[0], FrameOrigin::Elsewhere).len(), 5);
    // The last frame of the trace has no `at` line.
    assert_eq!(
        group(&p[0], FrameOrigin::Unplaced),
        ["makepad_platform::cx::Cx::inner_call_event_handler"]
    );
    // The two `.designer.rs` frames are in none of the groups: a line in a
    // file the designer rewrites is not a line to open.
    assert!(
        !p[0].frames.iter().any(|f| f
            .spot
            .as_ref()
            .is_some_and(|s| s.file.contains(".designer.rs"))),
        "{:#?}",
        p[0].frames
    );
}

/// `cargo run --release` of the same two-crate project (08/12/2026): the
/// panic is raised inside a path dependency, and the optimised build names
/// the frames without placing them. The only change made to it is that the
/// scratch folder it ran in was shortened to `C:\work\demo`.
const REAL_RELEASE: &str = include_str!("real_release.txt");

#[test]
fn a_release_run_still_shows_the_person_their_own_function() {
    let p = find_panics(REAL_RELEASE, &PathBuf::from(r"C:\work\demo\app"));
    assert_eq!(p.len(), 1, "{p:#?}");

    // Nothing of theirs is PLACED: the optimised build wrote no `at` line
    // for `panic_app::main`. This is the case the panel used to answer with a
    // single row and nothing under it.
    assert!(group(&p[0], FrameOrigin::Theirs).is_empty());
    assert!(
        group(&p[0], FrameOrigin::Unplaced).contains(&"panic_app::main"),
        "{:#?}",
        group(&p[0], FrameOrigin::Unplaced)
    );

    // The panic is in the dependency, and that is where the spot points --
    // truthfully, and it is a file that exists on disk, so the click opens it.
    assert_eq!(p[0].spot.file, r"C:\work\demo\helper\src\lib.rs");
    assert_eq!(
        p[0].message,
        "index out of bounds: the len is 2 but the index is 2"
    );

    // The toolchain's own frames, and the MSVC start-up code, are the rest.
    let elsewhere = group(&p[0], FrameOrigin::Elsewhere);
    assert!(
        elsewhere.contains(&"core::panicking::panic_bounds_check"),
        "{elsewhere:?}"
    );
    assert!(
        elsewhere.contains(&"__scrt_common_main_seh"),
        "{elsewhere:?}"
    );

    // The line after `note:` is cargo's own, and is not read as a frame.
    assert!(
        !p[0].frames.iter().any(|f| f.function.starts_with("error")),
        "{:#?}",
        p[0].frames
    );
}

#[test]
fn a_path_in_a_trace_is_absolute_by_its_own_shape_on_every_host() {
    // The answer must not depend on the machine reading the trace: CI found
    // this by running a Windows trace on a Linux runner, where
    // `Path::is_absolute` says `C:\work\...` is relative and a dependency's
    // frame landed in the person's own group.
    assert!(looks_absolute(r"C:\work\demo\helper\src\lib.rs"));
    assert!(looks_absolute("C:/work/demo/helper/src/lib.rs"));
    assert!(looks_absolute(r"D:\a\_work\1\s\src\exe_common.inl"));
    assert!(looks_absolute("/rustc/abc/library/std/src/rt.rs"));
    assert!(looks_absolute(r"\\build\share\src\lib.rs"), "a UNC path");

    assert!(!looks_absolute(r".\src\main.rs"));
    assert!(!looks_absolute("src/main.rs"));
    assert!(!looks_absolute(""));
    // Not a drive: a crate called `c` with a module path would be, and the
    // backtrace writes those too.
    assert!(!looks_absolute("c:lib.rs"));
    assert!(!looks_absolute("crate::thing"));
}
