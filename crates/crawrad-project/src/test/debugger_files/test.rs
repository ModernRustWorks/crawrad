use super::*;

fn pack(contents: &[u8]) -> Vec<u8> {
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gz.write_all(contents).unwrap();
    gz.finish().unwrap()
}

fn published(name: &str, packed: &[u8]) -> PublishedFile {
    PublishedFile {
        url: format!("{TRUSTED}debugger-test/{name}.gz"),
        file: name.to_string(),
        sha256: Sha256::digest(packed)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
        size: packed.len() as u64,
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("crawrad-debugger-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("lldb")
}

fn run(
    files: &[PublishedFile],
    folder: &Path,
    sent: &[u8],
    cancel: bool,
) -> (Result<(), InstallError>, Vec<InstallEvent>) {
    let mut events = Vec::new();
    let sent = sent.to_vec();
    let result = install(
        3,
        files,
        folder,
        &mut |_| Ok(Box::new(std::io::Cursor::new(sent.clone()))),
        &AtomicBool::new(cancel),
        &mut |e| events.push(e),
    );
    (result, events)
}

#[test]
fn every_file_arrives_unpacked_and_the_progress_reaches_the_end() {
    let folder = scratch("whole");
    let packed = pack(b"a debugger");
    let (result, events) = run(&[published("lldb-dap", &packed)], &folder, &packed, false);
    assert_eq!(result, Ok(()));
    assert_eq!(
        std::fs::read(folder.join("lldb-dap")).unwrap(),
        b"a debugger"
    );
    let size = packed.len() as u64;
    let last = InstallEvent::Progress {
        step: 3,
        done: size,
        total: Some(size),
    };
    assert!(events.contains(&last));
    assert!(matches!(
        events.last(),
        Some(InstallEvent::Finished { ok: true, .. })
    ));
}

#[test]
fn a_file_that_is_not_the_published_one_leaves_what_was_there() {
    let folder = scratch("tampered");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("lldb-dap"), b"the old one").unwrap();
    let packed = pack(b"a debugger");
    let other = pack(b"another program");
    for sent in [
        other.as_slice(),
        &packed[..packed.len() - 1],
        &[packed.as_slice(), b"x"].concat(),
    ] {
        let (result, _) = run(&[published("lldb-dap", &packed)], &folder, sent, false);
        assert!(
            matches!(result, Err(InstallError::StepFailed { step: 3, .. })),
            "{result:?}"
        );
        assert_eq!(
            std::fs::read(folder.join("lldb-dap")).unwrap(),
            b"the old one"
        );
    }
    assert_eq!(
        std::fs::read_dir(folder.parent().unwrap()).unwrap().count(),
        1
    );
}

#[test]
fn it_can_be_stopped_and_refuses_other_places_and_paths() {
    let folder = scratch("refused");
    let packed = pack(b"a debugger");
    let good = published("lldb-dap", &packed);
    assert_eq!(
        run(std::slice::from_ref(&good), &folder, &packed, true).0,
        Err(InstallError::Cancelled)
    );

    let elsewhere = PublishedFile {
        url: "https://example.org/lldb-dap.gz".into(),
        ..good.clone()
    };
    let (result, events) = run(&[elsewhere], &folder, &packed, false);
    assert!(matches!(result, Err(InstallError::UntrustedUrl(_))));
    assert!(events.is_empty());

    let outside = PublishedFile {
        file: "../lldb-dap".into(),
        ..good
    };
    assert!(run(&[outside], &folder, &packed, false).0.is_err());
    assert!(!folder.exists());
}

#[test]
fn the_list_is_well_written_and_brings_what_the_ide_looks_for() {
    for (host, adapter) in [
        (Host::WindowsX64, "lldb-dap.exe"),
        (Host::LinuxX64, "lldb-dap"),
        (Host::MacArm64, "lldb-dap"),
    ] {
        let files = published_for(host);
        assert!(files.iter().any(|f| f.file == adapter), "{host:?}");
        assert!(files.iter().any(|f| f.file == "LICENSE.TXT"), "{host:?}");
        for f in files {
            assert!(f.url.starts_with(TRUSTED), "{}", f.url);
            assert_eq!(f.sha256.len(), 64, "{}", f.file);
            assert!(f.size > 0);
        }
    }
    assert!(published_for(Host::WindowsArm64).is_empty());
}
