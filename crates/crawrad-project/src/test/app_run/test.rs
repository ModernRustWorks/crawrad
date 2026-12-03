use super::*;
use std::time::{Duration, Instant};

fn wait_end(run: &mut AppRun) -> AppEnd {
    let until = Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(end) = run.pump().pop() {
            return end;
        }
        assert!(Instant::now() < until, "the watched app never ended");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn shell(script: &str) -> Command {
    if cfg!(windows) {
        let mut c = Command::new("cmd");
        c.args(["/C", script]);
        c
    } else {
        let mut c = Command::new("sh");
        c.args(["-c", script]);
        c
    }
}

#[test]
fn a_panic_on_stderr_comes_back_when_the_app_ends() {
    let mut run = AppRun::default();
    let root = std::env::temp_dir();
    run.start(
        shell("echo thread 'main' panicked at src/main.rs:3:5: 1>&2 && echo boom 1>&2"),
        "calc",
        &root,
    )
    .unwrap();
    let end = wait_end(&mut run);
    assert_eq!(end.package, "calc");
    assert_eq!(end.panics.len(), 1);
    assert_eq!(end.panics[0].message, "boom");
    assert_eq!(end.panics[0].spot.line, 3);
}

#[test]
fn a_clean_end_has_no_panic_and_a_bad_program_fails_at_once() {
    let mut run = AppRun::default();
    run.start(shell("echo fine"), "calc", &std::env::temp_dir())
        .unwrap();
    assert!(wait_end(&mut run).panics.is_empty());
    let err = run
        .start(
            Command::new("crawrad-no-such-program-926"),
            "calc",
            &std::env::temp_dir(),
        )
        .unwrap_err();
    assert!(err.contains("could not launch crawrad-no-such-program-926"));
}

#[test]
fn a_panic_is_told_while_the_dead_app_is_still_held() {
    let mut run = AppRun::default();
    let script = if cfg!(windows) {
        "echo thread 'main' panicked at src/main.rs:3:5: 1>&2 && echo boom 1>&2 && ping -n 30 127.0.0.1 >nul"
    } else {
        "echo \"thread 'main' panicked at src/main.rs:3:5:\" 1>&2; echo boom 1>&2; sleep 30"
    };
    let started = Instant::now();
    run.start(shell(script), "calc", &std::env::temp_dir())
        .unwrap();
    let end = wait_end(&mut run);
    assert_eq!(end.panics[0].message, "boom");
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "it waited for the process"
    );
}

fn long_lived() -> Command {
    if cfg!(windows) {
        let mut c = crawrad_os::process::no_console("ping");
        c.args(["-n", "60", "127.0.0.1"]).stdout(Stdio::null());
        c
    } else {
        let mut c = Command::new("sleep");
        c.arg("60");
        c
    }
}

fn os_process_alive(pid: u32) -> bool {
    #[cfg(windows)]
    {
        let out = crawrad_os::process::no_console("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
            .output()
            .expect("tasklist must run on Windows");
        let needle = format!(",\"{pid}\",");
        String::from_utf8_lossy(&out.stdout).contains(&needle)
    }
    #[cfg(not(windows))]
    {
        Command::new("sh")
            .args(["-c", &format!("kill -0 {pid}")])
            .status()
            .is_ok_and(|s| s.success())
    }
}

#[test]
fn app_run_tracks_refuses_duplicate_and_stops_running_process() {
    let mut run = AppRun::default();
    let root = std::env::temp_dir();

    // Nothing running yet.
    assert_eq!(run.running(), None);
    assert_eq!(run.stop(), None);

    // 1. Start a long-lived process the `project.run` way and confirm it is alive.
    run.start(long_lived(), "demo", &root).unwrap();
    let pid = run.running().expect("started app must be seen as running");
    assert!(
        os_process_alive(pid),
        "OS process {pid} must be alive right after start"
    );

    // 2. A second start while the first is alive is refused, not duplicated.
    let err = run
        .start(long_lived(), "demo", &root)
        .expect_err("second start while running must be refused");
    assert_eq!(
        err,
        format!("Application is already running with PID {pid}.")
    );
    assert_eq!(run.running(), Some(pid));

    // 3. Stop actually kills and reaps the process.
    assert_eq!(run.stop(), Some(pid));
    assert_eq!(run.running(), None);
    assert!(
        !os_process_alive(pid),
        "OS process {pid} must be gone immediately after stop"
    );

    // 4. Stopping again with nothing running returns None.
    assert_eq!(run.stop(), None);

    // 5. After stop, a new start succeeds and can also be stopped cleanly.
    run.start(long_lived(), "demo", &root).unwrap();
    let second_pid = run
        .running()
        .expect("fresh start after stop must be seen as running");
    assert_eq!(run.stop(), Some(second_pid));
    assert!(!os_process_alive(second_pid));
}

#[test]
fn app_run_stop_returns_none_after_process_exits_on_its_own() {
    let mut run = AppRun::default();
    run.start(shell("echo fine"), "demo", &std::env::temp_dir())
        .unwrap();
    assert!(wait_end(&mut run).panics.is_empty());
    assert_eq!(run.running(), None);
    assert_eq!(run.stop(), None);
}
