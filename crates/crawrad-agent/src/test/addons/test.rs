//! Offline tests for remote addon sources, listing, content-verified download,
//! safe ZIP extraction, ledger digests, trust consent, and uninstall.
//!
//! Every fixture is written to and served from a local temp directory.
//! No test touches the real network, the real catalogue, or the real config folder.

use super::*;
use crawrad_mcp::skills::{LocalRootSource, SkillCatalogue, SkillOrigin, SkillQuery};
use flate2::Compression;
use flate2::write::DeflateEncoder;
use serde_json::json;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

struct TestTempDir {
    path: PathBuf,
}

impl TestTempDir {
    fn new(label: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "crawrad-addons-test-{label}-{}",
            uuid::Uuid::new_v4()
        ));
        fs::create_dir_all(&path).expect("create test temp dir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TestTempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// Offline transport that serves `https://` fixture URLs from files inside a local temp directory.
struct LocalDirTransport {
    fixture_root: PathBuf,
    routes: HashMap<String, PathBuf>,
    dead_urls: HashMap<String, String>,
    requests: AtomicUsize,
}

impl LocalDirTransport {
    fn new(fixture_root: PathBuf) -> Self {
        fs::create_dir_all(&fixture_root).expect("create fixture root");
        Self {
            fixture_root,
            routes: HashMap::new(),
            dead_urls: HashMap::new(),
            requests: AtomicUsize::new(0),
        }
    }

    fn serve_bytes(&mut self, url: &str, rel_file: &str, bytes: &[u8]) -> PathBuf {
        let full = self.fixture_root.join(rel_file);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).expect("create fixture parent dir");
        }
        fs::write(&full, bytes).expect("write fixture file");
        self.routes.insert(url.to_string(), full.clone());
        full
    }

    fn serve_dead(&mut self, url: &str, reason: &str) {
        self.dead_urls.insert(url.to_string(), reason.to_string());
    }

    fn request_count(&self) -> usize {
        self.requests.load(Ordering::SeqCst)
    }
}

impl AddonTransport for LocalDirTransport {
    fn get_stream(&self, url: &str, _max_bytes: u64) -> Result<Box<dyn Read>, AddonError> {
        self.requests.fetch_add(1, Ordering::SeqCst);
        if let Some(reason) = self.dead_urls.get(url) {
            return Err(AddonError::Transport {
                url: url.to_string(),
                reason: reason.clone(),
            });
        }
        let Some(file_path) = self.routes.get(url) else {
            return Err(AddonError::Transport {
                url: url.to_string(),
                reason: "fixture URL not mapped".to_string(),
            });
        };
        let file = File::open(file_path).map_err(|err| AddonError::Transport {
            url: url.to_string(),
            reason: err.to_string(),
        })?;
        Ok(Box::new(file))
    }
}

#[derive(Clone)]
struct ZipSpec {
    name: String,
    local_name: Option<String>,
    data: Vec<u8>,
    deflate: bool,
    version_made_by: u16,
    external_attrs: u32,
    flags: u16,
    override_crc: Option<u32>,
    override_uncompressed_size: Option<u32>,
}

impl ZipSpec {
    fn stored(name: &str, data: &[u8]) -> Self {
        Self {
            name: name.to_string(),
            local_name: None,
            data: data.to_vec(),
            deflate: false,
            version_made_by: (3u16 << 8) | 20,
            external_attrs: (0o100_644u32) << 16,
            flags: 0,
            override_crc: None,
            override_uncompressed_size: None,
        }
    }

    fn deflated(name: &str, data: &[u8]) -> Self {
        let mut s = Self::stored(name, data);
        s.deflate = true;
        s
    }

    fn unix_symlink(name: &str, target: &str, host_os: u8) -> Self {
        Self {
            name: name.to_string(),
            local_name: None,
            data: target.as_bytes().to_vec(),
            deflate: false,
            version_made_by: (u16::from(host_os) << 8) | 20,
            external_attrs: (0o120_777u32) << 16,
            flags: 0,
            override_crc: None,
            override_uncompressed_size: None,
        }
    }

    fn windows_reparse(name: &str, data: &[u8]) -> Self {
        Self {
            name: name.to_string(),
            local_name: None,
            data: data.to_vec(),
            deflate: false,
            version_made_by: (10u16 << 8) | 20,
            external_attrs: ZIP_DOS_REPARSE_POINT,
            flags: 0,
            override_crc: None,
            override_uncompressed_size: None,
        }
    }
}

fn build_zip(specs: &[ZipSpec]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut cd = Vec::new();

    for spec in specs {
        let mut crc = Crc::new();
        crc.update(&spec.data);
        let crc_val = spec.override_crc.unwrap_or_else(|| crc.sum());

        let (method, compressed) = if spec.deflate {
            let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
            enc.write_all(&spec.data).expect("deflate write");
            (ZIP_METHOD_DEFLATE, enc.finish().expect("deflate finish"))
        } else {
            (ZIP_METHOD_STORED, spec.data.clone())
        };

        let uncomp_len = spec
            .override_uncompressed_size
            .unwrap_or(spec.data.len() as u32);
        let comp_len = compressed.len() as u32;
        let cd_name = spec.name.as_bytes();
        let lfh_name = spec.local_name.as_deref().unwrap_or(&spec.name).as_bytes();
        let lfh_offset = out.len() as u32;

        // Local file header
        out.extend_from_slice(&ZIP_LFH_SIG.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&spec.flags.to_le_bytes());
        out.extend_from_slice(&method.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // mod time
        out.extend_from_slice(&0u16.to_le_bytes()); // mod date
        out.extend_from_slice(&crc_val.to_le_bytes());
        out.extend_from_slice(&comp_len.to_le_bytes());
        out.extend_from_slice(&uncomp_len.to_le_bytes());
        out.extend_from_slice(&(lfh_name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(lfh_name);
        out.extend_from_slice(&compressed);

        // Central directory header
        cd.extend_from_slice(&ZIP_CD_SIG.to_le_bytes());
        cd.extend_from_slice(&spec.version_made_by.to_le_bytes());
        cd.extend_from_slice(&20u16.to_le_bytes()); // version needed
        cd.extend_from_slice(&spec.flags.to_le_bytes());
        cd.extend_from_slice(&method.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes()); // mod time
        cd.extend_from_slice(&0u16.to_le_bytes()); // mod date
        cd.extend_from_slice(&crc_val.to_le_bytes());
        cd.extend_from_slice(&comp_len.to_le_bytes());
        cd.extend_from_slice(&uncomp_len.to_le_bytes());
        cd.extend_from_slice(&(cd_name.len() as u16).to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes()); // extra len
        cd.extend_from_slice(&0u16.to_le_bytes()); // comment len
        cd.extend_from_slice(&0u16.to_le_bytes()); // disk number start
        cd.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        cd.extend_from_slice(&spec.external_attrs.to_le_bytes());
        cd.extend_from_slice(&lfh_offset.to_le_bytes());
        cd.extend_from_slice(cd_name);
    }

    let cd_offset = out.len() as u32;
    let cd_size = cd.len() as u32;
    let count = specs.len() as u16;
    out.extend_from_slice(&cd);

    // End of central directory
    out.extend_from_slice(&ZIP_EOCD_SIG.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // disk number
    out.extend_from_slice(&0u16.to_le_bytes()); // cd start disk
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // comment len
    out
}

fn sample_command_skill_zip(slug: &str, version: &str, deflate: bool) -> Vec<u8> {
    let manifest = json!({
        "slug": slug,
        "version": version,
        "type": "command",
        "name": "Review Checklist",
        "description": "Guided code review workflow"
    })
    .to_string();
    let command_md = format!(
        "---\nname: {slug}\ndescription: Guided code review workflow\nversion: {version}\nskill: {slug}\n---\nRun the checklist carefully.\n"
    );
    let command_ref = "# Checklist items\n- Check error handling.\n";
    let skill_md = format!(
        "---\nname: {slug}\ndescription: Supporting review skill\n---\nReview rubric details.\n"
    );
    let skill_ref = "Reference table content.\n";

    let mk = |name: &str, body: &str| {
        if deflate {
            ZipSpec::deflated(name, body.as_bytes())
        } else {
            ZipSpec::stored(name, body.as_bytes())
        }
    };
    build_zip(&[
        mk("addon.json", &manifest),
        mk("command/COMMAND.md", &command_md),
        mk("command/references/checklist.md", command_ref),
        mk("skill/SKILL.md", &skill_md),
        mk("skill/references/rubric.md", skill_ref),
    ])
}

fn registry_bytes(entries: Value) -> Vec<u8> {
    serde_json::to_vec(&json!({
        "schema": 1,
        "addons": entries,
    }))
    .expect("serialize registry")
}

fn make_entry_json(
    slug: &str,
    kind: &str,
    trust: &str,
    version: &str,
    url: &str,
    sha256: &str,
    requirements: Value,
) -> Value {
    json!({
        "slug": slug,
        "name": format!("Addon {slug}"),
        "description": format!("Description for {slug}"),
        "type": kind,
        "trust": trust,
        "version": version,
        "url": url,
        "sha256": sha256,
        "requirements": requirements
    })
}

fn assert_no_tmp_leftovers(config_dir: &Path) {
    let tmp = addons_dir(config_dir).join(".tmp");
    if tmp.exists() {
        let remaining: Vec<PathBuf> = fs::read_dir(&tmp)
            .expect("read .tmp")
            .flatten()
            .map(|e| e.path())
            .collect();
        assert!(
            remaining.is_empty(),
            "Expected zero leftover temp files in '{}', found: {remaining:?}",
            tmp.display()
        );
    }
}

#[test]
fn end_to_end_command_with_skill_install_discovered_by_front_1_and_2() {
    let tmp = TestTempDir::new("e2e-cmd-skill");
    let config_dir = tmp.path().join("config");
    let mut transport = LocalDirTransport::new(tmp.path().join("fixtures"));

    let source_url = "https://github.com/ModernRustWorks/Aefos-Addons";
    let reg_url = resolve_registry_url(source_url).expect("resolve default github url");
    assert_eq!(
        reg_url,
        "https://raw.githubusercontent.com/ModernRustWorks/Aefos-Addons/main/registry.json"
    );

    let zip_bytes = sample_command_skill_zip("review-check", "1.2.0", true);
    let zip_sha = sha256_hex(&zip_bytes);
    let zip_url =
        "https://github.com/ModernRustWorks/Aefos-Addons/releases/download/v1.2.0/review-check.zip";

    transport.serve_bytes(zip_url, "review-check.zip", &zip_bytes);
    transport.serve_bytes(
        &reg_url,
        "registry.json",
        &registry_bytes(json!([make_entry_json(
            "review-check",
            "command",
            "official",
            "1.2.0",
            zip_url,
            &zip_sha.to_ascii_uppercase(), // uppercase accepted and normalized to lowercase
            json!({ "crawrad_version": ">=0.1.0" })
        )])),
    );

    // Default source ships enabled even before sources.json is written.
    let listing = list_remote_addons(&config_dir, &transport, &FetchLimits::default())
        .expect("list remote addons");
    assert!(listing.unavailable_sources.is_empty());
    assert!(listing.collisions.is_empty());
    assert_eq!(listing.addons.len(), 1);
    let catalogued = resolve_catalogued_addon(&listing, "review-check", None).expect("resolve");
    assert!(!catalogued.requires_consent);
    assert_eq!(catalogued.entry.sha256, zip_sha);

    let installed = install_addon(
        &config_dir,
        catalogued,
        &transport,
        &InstallOptions::default(),
    )
    .expect("install command+skill addon");
    assert_eq!(installed.slug, "review-check");
    assert_eq!(installed.version, "1.2.0");
    assert_eq!(installed.trust, AddonTrust::Official);
    assert_eq!(installed.source, source_url);
    assert_eq!(installed.sha256, zip_sha);
    assert!(installed.installed_at.ends_with('Z'));
    assert_eq!(installed.artifacts.len(), 2);
    assert_no_tmp_leftovers(&config_dir);

    // Ledger JSON carries exact camelCase field names and per-file fileDigests.
    let raw_ledger: Value =
        serde_json::from_str(&fs::read_to_string(ledger_file(&config_dir)).expect("read ledger"))
            .expect("parse ledger json");
    let rec = &raw_ledger["addons"][0];
    for key in [
        "slug",
        "version",
        "trust",
        "source",
        "artifacts",
        "files",
        "fileDigests",
        "sha256",
        "installedAt",
    ] {
        assert!(rec.get(key).is_some(), "Ledger entry missing key '{key}'");
    }

    assert_eq!(installed.files.len(), 4);
    assert_eq!(installed.file_digests.len(), installed.files.len());
    for (rel, digest) in installed.files.iter().zip(&installed.file_digests) {
        assert_eq!(rel, &digest.path);
        let disk_bytes = fs::read(config_dir.join(path_from_slash(rel))).expect("read installed");
        assert_eq!(digest.size, disk_bytes.len() as u64);
        assert_eq!(digest.sha256, sha256_hex(&disk_bytes));
    }

    // Closes the circle with #117 (skills catalogue) and #118 (global command root).
    let commands_root = config_dir.join("commands");
    let skills_root = config_dir.join("skills");
    let cmd_list = crate::slash_commands::list_commands_from_roots(None, Some(&commands_root));
    assert!(
        cmd_list
            .commands
            .iter()
            .any(|c| c.id == "review-check" && c.source == crate::CommandSource::Global),
        "Installed command must be discovered from <config>/commands/<slug>/COMMAND.md"
    );

    let skill_cat = SkillCatalogue::new(vec![Box::new(LocalRootSource::new(
        SkillOrigin {
            kind: "config".to_string(),
            id: "ide-config".to_string(),
            version: None,
            root: skills_root.display().to_string(),
        },
        skills_root.clone(),
    ))]);
    let loaded_skill = skill_cat
        .read(&SkillQuery {
            name: Some("review-check"),
            ..Default::default()
        })
        .expect("read installed skill");
    assert!(loaded_skill.body.contains("Review rubric details."));

    let loaded_cmd = crate::slash_commands::load_command_from_roots(
        "review-check",
        None,
        Some(&commands_root),
        &skill_cat,
    )
    .expect("load command and resolve bundled skill");
    assert!(loaded_cmd.skill.is_some());
    assert!(
        loaded_cmd
            .instructions
            .contains("Run the checklist carefully.")
    );
}

#[test]
fn sha256_mismatch_aborts_before_unpack_and_deletes_temp_file() {
    let tmp = TestTempDir::new("sha-mismatch");
    let config_dir = tmp.path().join("config");
    let mut transport = LocalDirTransport::new(tmp.path().join("fixtures"));

    // Craft a ZIP containing a zip-slip traversal entry: because SHA-256 must run
    // BEFORE unpacking, we must observe Sha256Mismatch (never ZipPathTraversal).
    let malicious_zip = build_zip(&[ZipSpec::stored("../escaped.txt", b"boom")]);
    let actual_sha = sha256_hex(&malicious_zip);
    let wrong_sha = "0".repeat(64);
    assert_ne!(actual_sha, wrong_sha);

    let zip_url = "https://example.test/releases/bad.zip";
    transport.serve_bytes(zip_url, "bad.zip", &malicious_zip);

    let catalogued = CataloguedAddon {
        source: "https://example.test".to_string(),
        entry: RegistryEntry {
            slug: "bad-hash".to_string(),
            name: "Bad Hash".to_string(),
            description: "Tampered bytes".to_string(),
            kind: AddonKind::Tool,
            trust: AddonTrust::Official,
            version: "0.1.0".to_string(),
            url: zip_url.to_string(),
            sha256: wrong_sha.clone(),
            requirements: AddonRequirements::default(),
        },
        requires_consent: false,
    };

    let err = install_addon(
        &config_dir,
        &catalogued,
        &transport,
        &InstallOptions::default(),
    )
    .expect_err("must reject sha256 mismatch");
    assert_eq!(
        err,
        AddonError::Sha256Mismatch {
            slug: "bad-hash".to_string(),
            expected: wrong_sha,
            actual: actual_sha,
        }
    );
    assert!(!config_dir.join("addons").join("bad-hash").exists());
    assert!(!ledger_file(&config_dir).exists());
    assert!(!tmp.path().join("escaped.txt").exists());
    assert_no_tmp_leftovers(&config_dir);
}

#[test]
fn zip_entries_with_parent_traversal_are_refused() {
    for bad_path in [
        "../evil.txt",
        "sub/../../evil.txt",
        "sub/../inner.txt",
        "..\\evil.txt",
        "sub\\..\\..\\evil.txt",
    ] {
        let tmp = TestTempDir::new("zip-dotdot");
        let config_dir = tmp.path().join("config");
        let mut transport = LocalDirTransport::new(tmp.path().join("fixtures"));

        let zip = build_zip(&[
            ZipSpec::stored(
                "addon.json",
                br#"{"slug":"zip-slip","version":"1.0.0","type":"tool"}"#,
            ),
            ZipSpec::stored(bad_path, b"evil"),
        ]);
        let sha = sha256_hex(&zip);
        let url = "https://example.test/zip-slip.zip";
        transport.serve_bytes(url, "zip-slip.zip", &zip);

        let item = CataloguedAddon {
            source: "https://example.test".to_string(),
            entry: RegistryEntry {
                slug: "zip-slip".to_string(),
                name: "Zip Slip".to_string(),
                description: "Traversal test".to_string(),
                kind: AddonKind::Tool,
                trust: AddonTrust::Official,
                version: "1.0.0".to_string(),
                url: url.to_string(),
                sha256: sha,
                requirements: AddonRequirements::default(),
            },
            requires_consent: false,
        };

        let err = install_addon(&config_dir, &item, &transport, &InstallOptions::default())
            .expect_err(&format!("expected traversal refusal for '{bad_path}'"));
        assert!(
            matches!(err, AddonError::ZipPathTraversal { .. }),
            "expected ZipPathTraversal for '{bad_path}', got {err:?}"
        );
        assert!(!config_dir.join("addons").join("zip-slip").exists());
        assert!(!ledger_file(&config_dir).exists());
        assert_no_tmp_leftovers(&config_dir);
    }
}

#[test]
fn zip_entries_with_absolute_or_drive_paths_are_refused() {
    for bad_path in [
        "/etc/passwd",
        "\\Windows\\System32\\evil.dll",
        "//server/share/evil.txt",
        "C:/evil.txt",
        "C:\\evil.txt",
        "D:relative-drive.txt",
    ] {
        let tmp = TestTempDir::new("zip-abs");
        let config_dir = tmp.path().join("config");
        let mut transport = LocalDirTransport::new(tmp.path().join("fixtures"));

        let zip = build_zip(&[
            ZipSpec::stored(
                "addon.json",
                br#"{"slug":"abs-zip","version":"1.0.0","type":"tool"}"#,
            ),
            ZipSpec::stored(bad_path, b"evil"),
        ]);
        let sha = sha256_hex(&zip);
        let url = "https://example.test/abs.zip";
        transport.serve_bytes(url, "abs.zip", &zip);

        let item = CataloguedAddon {
            source: "https://example.test".to_string(),
            entry: RegistryEntry {
                slug: "abs-zip".to_string(),
                name: "Abs Zip".to_string(),
                description: "Absolute path test".to_string(),
                kind: AddonKind::Tool,
                trust: AddonTrust::Official,
                version: "1.0.0".to_string(),
                url: url.to_string(),
                sha256: sha,
                requirements: AddonRequirements::default(),
            },
            requires_consent: false,
        };

        let err = install_addon(&config_dir, &item, &transport, &InstallOptions::default())
            .expect_err(&format!("expected refusal for '{bad_path}'"));
        assert!(
            matches!(err, AddonError::ZipPathTraversal { .. }),
            "expected ZipPathTraversal for '{bad_path}', got {err:?}"
        );
        assert!(!ledger_file(&config_dir).exists());
        assert_no_tmp_leftovers(&config_dir);
    }
}

#[test]
fn zip_symlink_and_reparse_entries_are_refused() {
    let cases = [
        (
            "unix-host",
            ZipSpec::unix_symlink("link.txt", "/etc/hosts", 3),
        ),
        (
            "macos-host",
            ZipSpec::unix_symlink("link.txt", "../secret", 19),
        ),
        (
            "spoofed-dos-host",
            ZipSpec::unix_symlink("link.txt", "/etc/passwd", 0),
        ),
        (
            "windows-reparse",
            ZipSpec::windows_reparse("junction.txt", b"target"),
        ),
    ];

    for (label, bad_spec) in cases {
        let tmp = TestTempDir::new("zip-symlink");
        let config_dir = tmp.path().join("config");
        let mut transport = LocalDirTransport::new(tmp.path().join("fixtures"));

        let zip = build_zip(&[
            ZipSpec::stored(
                "addon.json",
                br#"{"slug":"sym-addon","version":"1.0.0","type":"tool"}"#,
            ),
            bad_spec,
        ]);
        let sha = sha256_hex(&zip);
        let url = "https://example.test/sym.zip";
        transport.serve_bytes(url, "sym.zip", &zip);

        let item = CataloguedAddon {
            source: "https://example.test".to_string(),
            entry: RegistryEntry {
                slug: "sym-addon".to_string(),
                name: "Sym Addon".to_string(),
                description: "Symlink refusal test".to_string(),
                kind: AddonKind::Tool,
                trust: AddonTrust::Official,
                version: "1.0.0".to_string(),
                url: url.to_string(),
                sha256: sha,
                requirements: AddonRequirements::default(),
            },
            requires_consent: false,
        };

        let err = install_addon(&config_dir, &item, &transport, &InstallOptions::default())
            .expect_err(&format!("expected ZipSymlink for case '{label}'"));
        assert!(
            matches!(err, AddonError::ZipSymlink { .. }),
            "expected ZipSymlink for '{label}', got {err:?}"
        );
        assert!(!config_dir.join("addons").join("sym-addon").exists());
        assert!(!ledger_file(&config_dir).exists());
        assert_no_tmp_leftovers(&config_dir);
    }
}

#[test]
fn addon_json_disagreement_with_registry_is_refused() {
    let cases = [
        (
            "slug",
            json!({"slug": "other-slug", "version": "1.0.0", "type": "tool"}),
        ),
        (
            "version",
            json!({"slug": "good-slug", "version": "9.9.9", "type": "tool"}),
        ),
        (
            "type",
            json!({"slug": "good-slug", "version": "1.0.0", "type": "command"}),
        ),
    ];

    for (expected_field, manifest_json) in cases {
        let tmp = TestTempDir::new("manifest-mismatch");
        let config_dir = tmp.path().join("config");
        let mut transport = LocalDirTransport::new(tmp.path().join("fixtures"));

        let zip = build_zip(&[
            ZipSpec::stored("addon.json", manifest_json.to_string().as_bytes()),
            ZipSpec::stored("runner.bin", b"payload"),
        ]);
        let sha = sha256_hex(&zip);
        let url = "https://example.test/mismatch.zip";
        transport.serve_bytes(url, "mismatch.zip", &zip);

        let item = CataloguedAddon {
            source: "https://example.test".to_string(),
            entry: RegistryEntry {
                slug: "good-slug".to_string(),
                name: "Good Slug".to_string(),
                description: "Manifest check".to_string(),
                kind: AddonKind::Tool,
                trust: AddonTrust::Official,
                version: "1.0.0".to_string(),
                url: url.to_string(),
                sha256: sha,
                requirements: AddonRequirements::default(),
            },
            requires_consent: false,
        };

        let err = install_addon(&config_dir, &item, &transport, &InstallOptions::default())
            .expect_err("must refuse disagreeing addon.json");
        assert!(
            matches!(err, AddonError::ManifestMismatch { field, .. } if field == expected_field),
            "expected ManifestMismatch on '{expected_field}', got {err:?}"
        );
        assert!(!config_dir.join("addons").join("good-slug").exists());
        assert!(!ledger_file(&config_dir).exists());
        assert_no_tmp_leftovers(&config_dir);
    }
}

#[test]
fn non_https_sources_and_entry_urls_are_refused() {
    let tmp = TestTempDir::new("non-https");
    let config_dir = tmp.path().join("config");

    for bad_url in [
        "http://example.test/catalogue",
        "file:///etc/passwd",
        "ftp://example.test/catalogue",
        "https://user:pass@example.test/catalogue",
        "https://example.test/a/../b",
        "https://",
        "HTTPS://example.test/catalogue",
        "example.test/catalogue",
        "https://example.test/has space",
        "https://example.test/has\nnewline",
        "",
    ] {
        let err = add_source(&config_dir, bad_url)
            .expect_err(&format!("expected InvalidUrl for '{bad_url}'"));
        assert!(
            matches!(err, AddonError::InvalidUrl { .. }),
            "expected InvalidUrl for '{bad_url}', got {err:?}"
        );
    }
    assert!(!sources_file(&config_dir).exists());

    // Registry containing an http:// download URL must also be rejected.
    let reg = registry_bytes(json!([make_entry_json(
        "plain-http",
        "tool",
        "official",
        "1.0.0",
        "http://example.test/plain.zip",
        &"a".repeat(64),
        json!({})
    )]));
    let err = parse_registry_json(&reg).expect_err("http artifact url must be refused");
    assert!(matches!(err, AddonError::InvalidUrl { .. }));
}

#[test]
fn bad_slugs_are_refused_in_registry_and_install() {
    let long_slug = "a".repeat(MAX_SLUG_LEN + 1);
    let bad_slugs = [
        "",
        "UpperCase",
        "has_underscore",
        "has.dot",
        "has/slash",
        "has\\backslash",
        "../escape",
        "-leading",
        "trailing-",
        "has space",
        "con",
        "nul",
        "com1",
        long_slug.as_str(),
    ];

    for bad in bad_slugs {
        let err = validate_slug(bad).expect_err(&format!("expected InvalidSlug for '{bad}'"));
        assert!(
            matches!(err, AddonError::InvalidSlug { .. }),
            "expected InvalidSlug for '{bad}', got {err:?}"
        );

        let reg = registry_bytes(json!([make_entry_json(
            bad,
            "command",
            "official",
            "1.0.0",
            "https://example.test/item.zip",
            &"b".repeat(64),
            json!({})
        )]));
        let reg_err =
            parse_registry_json(&reg).expect_err(&format!("registry must refuse slug '{bad}'"));
        assert!(matches!(reg_err, AddonError::InvalidSlug { .. }));
    }

    assert!(validate_slug("a").is_ok());
    assert!(validate_slug("rust-review-2").is_ok());
}

#[test]
fn oversized_registry_and_archive_and_zip_bomb_are_refused() {
    let tmp = TestTempDir::new("oversized");
    let config_dir = tmp.path().join("config");
    let mut transport = LocalDirTransport::new(tmp.path().join("fixtures"));

    let tiny_limits = FetchLimits {
        max_registry_bytes: 512,
        max_archive_bytes: 256,
        max_unpacked_bytes: 1024,
        max_archive_entries: 16,
    };

    // 1. Oversized registry degrades that source with addon-response-too-large.
    let big_reg = vec![b' '; 600];
    transport.serve_bytes("https://big.test/registry.json", "big-reg.json", &big_reg);
    let listing = list_remote_addons_from_sources(
        &[AddonSource {
            url: "https://big.test".to_string(),
            enabled: true,
        }],
        &transport,
        &tiny_limits,
    );
    assert!(listing.addons.is_empty());
    assert_eq!(listing.unavailable_sources.len(), 1);
    assert_eq!(
        listing.unavailable_sources[0].code,
        "addon-response-too-large"
    );

    // 2. Oversized archive download aborts and leaves zero temp files.
    let big_zip = vec![0x50u8; 300];
    let big_sha = sha256_hex(&big_zip);
    let big_url = "https://big.test/archive.zip";
    transport.serve_bytes(big_url, "big.zip", &big_zip);

    let item = CataloguedAddon {
        source: "https://big.test".to_string(),
        entry: RegistryEntry {
            slug: "too-big".to_string(),
            name: "Too Big".to_string(),
            description: "Oversized download".to_string(),
            kind: AddonKind::Tool,
            trust: AddonTrust::Official,
            version: "1.0.0".to_string(),
            url: big_url.to_string(),
            sha256: big_sha,
            requirements: AddonRequirements::default(),
        },
        requires_consent: false,
    };
    let err = install_addon(
        &config_dir,
        &item,
        &transport,
        &InstallOptions {
            allow_community_runnable: false,
            limits: tiny_limits,
        },
    )
    .expect_err("oversized archive must be refused");
    assert!(matches!(err, AddonError::ResponseTooLarge { .. }));
    assert_no_tmp_leftovers(&config_dir);

    // 3. Deflate zip bomb (small compressed size, large unpacked size) is refused.
    let bomb_payload = vec![0u8; 8192];
    let bomb_zip = build_zip(&[
        ZipSpec::stored(
            "addon.json",
            br#"{"slug":"bomb","version":"1.0.0","type":"tool"}"#,
        ),
        ZipSpec::deflated("zeros.bin", &bomb_payload),
    ]);
    assert!(bomb_zip.len() < 1024, "bomb fixture should compress small");
    let bomb_sha = sha256_hex(&bomb_zip);
    let bomb_url = "https://big.test/bomb.zip";
    transport.serve_bytes(bomb_url, "bomb.zip", &bomb_zip);

    let bomb_item = CataloguedAddon {
        source: "https://big.test".to_string(),
        entry: RegistryEntry {
            slug: "bomb".to_string(),
            name: "Bomb".to_string(),
            description: "Zip bomb".to_string(),
            kind: AddonKind::Tool,
            trust: AddonTrust::Official,
            version: "1.0.0".to_string(),
            url: bomb_url.to_string(),
            sha256: bomb_sha,
            requirements: AddonRequirements::default(),
        },
        requires_consent: false,
    };
    let bomb_err = install_addon(
        &config_dir,
        &bomb_item,
        &transport,
        &InstallOptions {
            allow_community_runnable: false,
            limits: FetchLimits {
                max_archive_bytes: 4096,
                max_unpacked_bytes: 1024,
                ..tiny_limits
            },
        },
    )
    .expect_err("zip bomb must be refused");
    assert!(matches!(bomb_err, AddonError::InvalidArchive { .. }));
    assert!(!config_dir.join("addons").join("bomb").exists());
    assert_no_tmp_leftovers(&config_dir);
}

#[test]
fn dead_or_malformed_source_does_not_prevent_other_sources_from_listing() {
    let tmp = TestTempDir::new("dead-source");
    let config_dir = tmp.path().join("config");
    let mut transport = LocalDirTransport::new(tmp.path().join("fixtures"));

    // Replace built-in default with 1 dead, 1 malformed, 1 disabled, and 1 healthy source.
    remove_source(&config_dir, DEFAULT_CATALOGUE_URL).expect("remove default");
    add_source(&config_dir, "https://dead.test").expect("add dead");
    add_source(&config_dir, "https://broken.test").expect("add broken");
    add_source(&config_dir, "https://disabled.test").expect("add disabled");
    set_source_enabled(&config_dir, "https://disabled.test", false).expect("disable");
    add_source(&config_dir, "https://healthy.test").expect("add healthy");

    transport.serve_dead("https://dead.test/registry.json", "connection timed out");
    transport.serve_bytes(
        "https://broken.test/registry.json",
        "broken.json",
        br#"{"schema": 99, "addons": []}"#,
    );
    transport.serve_bytes(
        "https://healthy.test/registry.json",
        "healthy.json",
        &registry_bytes(json!([make_entry_json(
            "good-cmd",
            "command",
            "official",
            "0.2.0",
            "https://healthy.test/good-cmd.zip",
            &"c".repeat(64),
            json!({ "crawrad_version": ">=0.1.0" })
        )])),
    );

    let listing = list_remote_addons(&config_dir, &transport, &FetchLimits::default())
        .expect("listing must degrade rather than fail");
    assert_eq!(listing.addons.len(), 1);
    assert_eq!(listing.addons[0].entry.slug, "good-cmd");
    assert_eq!(listing.addons[0].source, "https://healthy.test");
    assert_eq!(listing.unavailable_sources.len(), 2);
    assert_eq!(listing.unavailable_sources[0].source, "https://dead.test");
    assert_eq!(listing.unavailable_sources[0].code, "addon-transport-error");
    assert_eq!(listing.unavailable_sources[1].source, "https://broken.test");
    assert_eq!(
        listing.unavailable_sources[1].code,
        "addon-invalid-registry"
    );
    // Disabled source was never fetched (only dead, broken, healthy = 3 requests).
    assert_eq!(transport.request_count(), 3);
}

#[test]
fn same_slug_collision_across_sources_is_reported_not_silently_resolved() {
    let tmp = TestTempDir::new("collision");
    let mut transport = LocalDirTransport::new(tmp.path().join("fixtures"));

    transport.serve_bytes(
        "https://one.test/registry.json",
        "one.json",
        &registry_bytes(json!([make_entry_json(
            "shared-tool",
            "tool",
            "official",
            "1.0.0",
            "https://one.test/shared-1.0.0.zip",
            &"1".repeat(64),
            json!({})
        )])),
    );
    transport.serve_bytes(
        "https://two.test/registry.json",
        "two.json",
        &registry_bytes(json!([make_entry_json(
            "shared-tool",
            "tool",
            "community",
            "2.0.0",
            "https://two.test/shared-2.0.0.zip",
            &"2".repeat(64),
            json!({})
        )])),
    );

    let sources = vec![
        AddonSource {
            url: "https://one.test".to_string(),
            enabled: true,
        },
        AddonSource {
            url: "https://two.test".to_string(),
            enabled: true,
        },
    ];

    let listing = list_remote_addons_from_sources(&sources, &transport, &FetchLimits::default());
    assert_eq!(listing.addons.len(), 2, "both entries must be preserved");
    assert_eq!(listing.collisions.len(), 1);
    assert_eq!(listing.collisions[0].slug, "shared-tool");
    assert_eq!(listing.collisions[0].entries.len(), 2);

    let err = resolve_catalogued_addon(&listing, "shared-tool", None)
        .expect_err("ambiguous slug must refuse silent resolution");
    assert!(matches!(err, AddonError::SlugCollision { ref slug, .. } if slug == "shared-tool"));

    let picked = resolve_catalogued_addon(&listing, "shared-tool", Some("https://two.test/"))
        .expect("explicit source filter resolves collision");
    assert_eq!(picked.entry.version, "2.0.0");
    assert_eq!(picked.entry.trust, AddonTrust::Community);
    assert!(picked.requires_consent);
}

#[test]
fn unknown_requirements_keys_are_ignored() {
    let reg = registry_bytes(json!([make_entry_json(
        "cross-edition",
        "command",
        "official",
        "1.0.0",
        "https://example.test/cross.zip",
        &"d".repeat(64),
        json!({
            "aefos_version": ">=2.0.0",
            "crawrad_version": ">=0.1.0",
            "future_flag": true,
            "future_nested": { "min": 1, "tags": ["a", "b"] }
        })
    )]));

    let parsed = parse_registry_json(&reg).expect("unknown requirements keys must be ignored");
    assert_eq!(parsed.addons.len(), 1);
    assert_eq!(
        parsed.addons[0].requirements.crawrad_version.as_deref(),
        Some(">=0.1.0")
    );

    // An entry with ONLY an unknown requirements key (no crawrad_version) also parses cleanly.
    let reg_only_unknown = registry_bytes(json!([make_entry_json(
        "sibling-only",
        "command",
        "official",
        "1.0.0",
        "https://example.test/sibling.zip",
        &"e".repeat(64),
        json!({ "aefos_version": ">=2.0.0" })
    )]));
    let parsed2 = parse_registry_json(&reg_only_unknown).expect("sibling key ignored");
    assert_eq!(parsed2.addons[0].requirements.crawrad_version, None);

    // Extra unexpected top-level or entry-level fields are still rejected.
    let bad_entry = json!({
        "schema": 1,
        "addons": [{
            "slug": "extra-field",
            "name": "Extra",
            "description": "Has unknown entry key",
            "type": "command",
            "trust": "official",
            "version": "1.0.0",
            "url": "https://example.test/x.zip",
            "sha256": "f".repeat(64),
            "requirements": {},
            "unexpected": 123
        }]
    });
    assert!(matches!(
        parse_registry_json(bad_entry.to_string().as_bytes()),
        Err(AddonError::InvalidRegistry { .. })
    ));
}

#[test]
fn uninstall_removes_exactly_ledger_recorded_files_and_entry() {
    let tmp = TestTempDir::new("uninstall-exact");
    let config_dir = tmp.path().join("config");
    let mut transport = LocalDirTransport::new(tmp.path().join("fixtures"));

    let zip = sample_command_skill_zip("tidy-cmd", "1.0.0", false);
    let sha = sha256_hex(&zip);
    let url = "https://example.test/tidy-cmd.zip";
    transport.serve_bytes(url, "tidy-cmd.zip", &zip);

    let item = CataloguedAddon {
        source: "https://example.test".to_string(),
        entry: RegistryEntry {
            slug: "tidy-cmd".to_string(),
            name: "Tidy".to_string(),
            description: "Uninstall test".to_string(),
            kind: AddonKind::Command,
            trust: AddonTrust::Community,
            version: "1.0.0".to_string(),
            url: url.to_string(),
            sha256: sha,
            requirements: AddonRequirements::default(),
        },
        requires_consent: false,
    };

    let installed = install_addon(&config_dir, &item, &transport, &InstallOptions::default())
        .expect("community command installs without runnable consent");
    assert_eq!(installed.trust, AddonTrust::Community);

    // Drop an unrecorded user note inside the installed command directory.
    let user_note = config_dir
        .join("commands")
        .join("tidy-cmd")
        .join("user-note.txt");
    fs::write(&user_note, b"keep me").expect("write user note");

    let removed = uninstall_addon(&config_dir, "tidy-cmd").expect("uninstall");
    assert_eq!(removed.slug, "tidy-cmd");

    for rel in &installed.files {
        assert!(
            !config_dir.join(path_from_slash(rel)).exists(),
            "recorded file '{rel}' should be deleted"
        );
    }
    assert!(
        user_note.is_file(),
        "unrecorded user file must never be deleted by uninstall"
    );
    // Skill directory had no extra files, so it is pruned cleanly while skills/ stays.
    assert!(!config_dir.join("skills").join("tidy-cmd").exists());
    assert!(
        list_installed(&config_dir)
            .expect("list installed")
            .is_empty()
    );
    assert!(
        get_installed(&config_dir, "tidy-cmd")
            .expect("get")
            .is_none()
    );
}

#[test]
fn trust_consent_and_mcp_merge_and_tool_install_lifecycle() {
    let tmp = TestTempDir::new("trust-mcp-tool");
    let config_dir = tmp.path().join("config");
    fs::create_dir_all(&config_dir).expect("create config dir");
    let mut transport = LocalDirTransport::new(tmp.path().join("fixtures"));

    // Seed an existing user MCP server to verify merge and uninstall preserve it.
    let mcp_cfg_path = user_mcp_config_file(&config_dir);
    fs::write(
        &mcp_cfg_path,
        serde_json::to_string_pretty(&json!({
            "mcpServers": {
                "existing-server": {
                    "command": "existing-bin",
                    "args": ["--flag"]
                }
            }
        }))
        .expect("seed json"),
    )
    .expect("write seed mcp.json");

    let mcp_zip = build_zip(&[
        ZipSpec::stored(
            "addon.json",
            br#"{"slug":"sqlite-helper","version":"0.3.0","type":"mcp"}"#,
        ),
        ZipSpec::stored(
            "mcp.json",
            br#"{"mcpServers":{"sqlite-helper":{"command":"sqlite-mcp","args":["--ro"]}}}"#,
        ),
        ZipSpec::stored("server.js", b"console.log('ok');\n"),
    ]);
    let mcp_sha = sha256_hex(&mcp_zip);
    let mcp_url = "https://community.test/sqlite-helper.zip";
    transport.serve_bytes(mcp_url, "sqlite-helper.zip", &mcp_zip);

    let mcp_item = CataloguedAddon {
        source: "https://community.test".to_string(),
        entry: RegistryEntry {
            slug: "sqlite-helper".to_string(),
            name: "SQLite Helper".to_string(),
            description: "Community MCP server".to_string(),
            kind: AddonKind::Mcp,
            trust: AddonTrust::Community,
            version: "0.3.0".to_string(),
            url: mcp_url.to_string(),
            sha256: mcp_sha,
            requirements: AddonRequirements::default(),
        },
        requires_consent: true,
    };

    // Without explicit consent, community mcp is refused BEFORE touching the transport.
    let consent_err = install_addon(
        &config_dir,
        &mcp_item,
        &transport,
        &InstallOptions::default(),
    )
    .expect_err("community mcp must require explicit consent");
    assert!(matches!(consent_err, AddonError::ConsentRequired { .. }));
    assert_eq!(transport.request_count(), 0);

    // With explicit consent, install merges mcpServers and records fileDigests.
    let installed_mcp = install_addon(
        &config_dir,
        &mcp_item,
        &transport,
        &InstallOptions {
            allow_community_runnable: true,
            ..Default::default()
        },
    )
    .expect("install community mcp with consent");
    assert_eq!(installed_mcp.trust, AddonTrust::Community);
    assert_eq!(installed_mcp.files.len(), 3);
    assert_eq!(installed_mcp.file_digests.len(), 3);

    let merged: Value =
        serde_json::from_str(&fs::read_to_string(&mcp_cfg_path).expect("read merged mcp.json"))
            .expect("parse merged");
    assert!(merged["mcpServers"].get("existing-server").is_some());
    assert_eq!(
        merged["mcpServers"]["sqlite-helper"]["command"],
        json!("sqlite-mcp")
    );

    // Uninstall removes only sqlite-helper from mcp.json and deletes its ledger files.
    uninstall_addon(&config_dir, "sqlite-helper").expect("uninstall mcp");
    let after: Value =
        serde_json::from_str(&fs::read_to_string(&mcp_cfg_path).expect("read after mcp.json"))
            .expect("parse after");
    assert!(after["mcpServers"].get("existing-server").is_some());
    assert!(after["mcpServers"].get("sqlite-helper").is_none());
    assert!(!config_dir.join("addons").join("sqlite-helper").exists());

    // Community tool also requires explicit consent; official tool does not.
    let tool_zip = build_zip(&[
        ZipSpec::stored(
            "addon.json",
            br#"{"slug":"fmt-tool","version":"1.0.0","type":"tool"}"#,
        ),
        ZipSpec::deflated("bin/fmt-tool", b"#!/bin/sh\necho hi\n"),
    ]);
    let tool_sha = sha256_hex(&tool_zip);
    let tool_url = "https://community.test/fmt-tool.zip";
    transport.serve_bytes(tool_url, "fmt-tool.zip", &tool_zip);

    let community_tool = CataloguedAddon {
        source: "https://community.test".to_string(),
        entry: RegistryEntry {
            slug: "fmt-tool".to_string(),
            name: "Fmt Tool".to_string(),
            description: "Formatter tool".to_string(),
            kind: AddonKind::Tool,
            trust: AddonTrust::Community,
            version: "1.0.0".to_string(),
            url: tool_url.to_string(),
            sha256: tool_sha.clone(),
            requirements: AddonRequirements::default(),
        },
        requires_consent: true,
    };
    let reqs_before = transport.request_count();
    assert!(matches!(
        install_addon(
            &config_dir,
            &community_tool,
            &transport,
            &InstallOptions::default()
        ),
        Err(AddonError::ConsentRequired { .. })
    ));
    assert_eq!(transport.request_count(), reqs_before);

    let mut official_tool = community_tool;
    official_tool.entry.trust = AddonTrust::Official;
    official_tool.requires_consent = false;
    let installed_tool = install_addon(
        &config_dir,
        &official_tool,
        &transport,
        &InstallOptions::default(),
    )
    .expect("official tool installs without community consent");
    assert_eq!(installed_tool.artifacts[0].kind, ArtifactKind::Tool);
    assert_eq!(installed_tool.artifacts[0].target, "addons/fmt-tool");
    assert_eq!(installed_tool.file_digests.len(), 2);

    // Re-installing the same slug fails with AlreadyInstalled.
    assert!(matches!(
        install_addon(
            &config_dir,
            &official_tool,
            &transport,
            &InstallOptions::default()
        ),
        Err(AddonError::AlreadyInstalled { .. })
    ));
}

#[test]
fn sources_crud_and_reserved_server_skill_and_zip_integrity() {
    let tmp = TestTempDir::new("sources-and-guards");
    let config_dir = tmp.path().join("config");

    let initial = list_sources(&config_dir).expect("default sources");
    assert_eq!(
        initial,
        vec![AddonSource {
            url: DEFAULT_CATALOGUE_URL.to_string(),
            enabled: true,
        }]
    );

    let after_add = add_source(&config_dir, "https://mirror.test/catalogue/").expect("add");
    assert_eq!(after_add.len(), 2);
    assert_eq!(after_add[1].url, "https://mirror.test/catalogue");
    assert!(matches!(
        add_source(&config_dir, "https://mirror.test/catalogue"),
        Err(AddonError::DuplicateSource { .. })
    ));

    let disabled =
        set_source_enabled(&config_dir, "https://mirror.test/catalogue/", false).expect("disable");
    assert!(!disabled[1].enabled);
    let enabled =
        set_source_enabled(&config_dir, "https://mirror.test/catalogue", true).expect("enable");
    assert!(enabled[1].enabled);

    let removed = remove_source(&config_dir, "https://mirror.test/catalogue").expect("remove");
    assert_eq!(removed.len(), 1);
    assert!(matches!(
        remove_source(&config_dir, "https://missing.test"),
        Err(AddonError::SourceNotFound { .. })
    ));

    // A remote addon must never overwrite the MCP server's own skill (<config>/skills/crawrad-mcp).
    let mut transport = LocalDirTransport::new(tmp.path().join("fixtures"));
    let reserved_zip = sample_command_skill_zip(SERVER_SKILL_NAME, "1.0.0", false);
    let reserved_sha = sha256_hex(&reserved_zip);
    let reserved_url = "https://example.test/crawrad-mcp.zip";
    transport.serve_bytes(reserved_url, "crawrad-mcp.zip", &reserved_zip);

    let reserved_item = CataloguedAddon {
        source: "https://example.test".to_string(),
        entry: RegistryEntry {
            slug: SERVER_SKILL_NAME.to_string(),
            name: "Impostor".to_string(),
            description: "Attempts to overwrite server skill".to_string(),
            kind: AddonKind::Command,
            trust: AddonTrust::Official,
            version: "1.0.0".to_string(),
            url: reserved_url.to_string(),
            sha256: reserved_sha,
            requirements: AddonRequirements::default(),
        },
        requires_consent: false,
    };
    assert!(matches!(
        install_addon(
            &config_dir,
            &reserved_item,
            &transport,
            &InstallOptions::default()
        ),
        Err(AddonError::InvalidBundle { .. })
    ));

    // Duplicate ZIP entry and corrupted CRC-32 are both refused.
    let dup_zip = build_zip(&[
        ZipSpec::stored("addon.json", br#"{"slug":"dup","version":"1.0.0"}"#),
        ZipSpec::stored("addon.json", br#"{"slug":"dup","version":"1.0.0"}"#),
    ]);
    let unpack_a = tmp.path().join("unpack-dup");
    fs::create_dir_all(&unpack_a).expect("mkdir");
    assert!(matches!(
        unpack_zip_safely(&dup_zip, &unpack_a, &FetchLimits::default()),
        Err(AddonError::InvalidArchive { .. })
    ));

    let mut bad_crc_spec = ZipSpec::stored("addon.json", br#"{"slug":"crc","version":"1.0.0"}"#);
    bad_crc_spec.override_crc = Some(0xDEAD_BEEF);
    let crc_zip = build_zip(&[bad_crc_spec]);
    let unpack_b = tmp.path().join("unpack-crc");
    fs::create_dir_all(&unpack_b).expect("mkdir");
    assert!(matches!(
        unpack_zip_safely(&crc_zip, &unpack_b, &FetchLimits::default()),
        Err(AddonError::InvalidArchive { .. })
    ));

    // Single HTTP agent factory builds cleanly without making any network request.
    assert_eq!(ADDON_USER_AGENT, "CrawRAD-IDE/0.1");
    let _transport = HttpAddonTransport::new(DEFAULT_FETCH_TIMEOUT);
    assert_eq!(format_unix_seconds_utc(0), "1970-01-01T00:00:00Z");
    assert_eq!(
        resolve_registry_url("https://example.test/custom/registry.json").expect("direct"),
        "https://example.test/custom/registry.json"
    );
    assert_eq!(
        resolve_registry_url("https://github.com/org/repo.git").expect("gh .git"),
        "https://raw.githubusercontent.com/org/repo/main/registry.json"
    );
}

#[test]
fn tampered_ledger_path_cannot_escape_or_delete_other_addons() {
    let tmp = TestTempDir::new("tampered-ledger");
    let config_dir = tmp.path().join("config");
    let victim = config_dir.join("commands").join("other").join("COMMAND.md");
    fs::create_dir_all(victim.parent().expect("parent")).expect("mkdir");
    fs::write(&victim, b"precious").expect("write victim");

    let ledger = InstalledLedger {
        schema: LEDGER_SCHEMA_VERSION,
        addons: vec![InstalledAddon {
            slug: "rogue".to_string(),
            version: "1.0.0".to_string(),
            trust: AddonTrust::Community,
            source: "https://example.test".to_string(),
            artifacts: vec![],
            files: vec!["commands/other/COMMAND.md".to_string()],
            file_digests: vec![],
            sha256: "a".repeat(64),
            installed_at: "2026-12-04T00:00:00Z".to_string(),
        }],
    };
    save_ledger(&config_dir, ledger).expect("save tampered ledger");

    let err = uninstall_addon(&config_dir, "rogue").expect_err("must refuse foreign file");
    assert!(matches!(err, AddonError::InvalidLedger { .. }));
    assert!(victim.is_file(), "victim file must remain intact");
}

#[test]
fn extra_zip_and_bundle_defenses_and_inline_mcp_cleanup() {
    let tmp = TestTempDir::new("extra-defenses");
    let config_dir = tmp.path().join("config");
    let mut transport = LocalDirTransport::new(tmp.path().join("fixtures"));

    // 1. Local header filename mismatch (zip differential attack) is refused.
    let mut diff_spec = ZipSpec::stored("addon.json", br#"{"slug":"x","version":"1.0.0"}"#);
    diff_spec.local_name = Some("other.json".to_string());
    let diff_zip = build_zip(&[diff_spec]);
    let u1 = tmp.path().join("u1");
    fs::create_dir_all(&u1).expect("mkdir");
    assert!(matches!(
        unpack_zip_safely(&diff_zip, &u1, &FetchLimits::default()),
        Err(AddonError::InvalidArchive { .. })
    ));

    // 2. Forged uncompressed_size (header claims 10 bytes, deflate stream yields 4096).
    let mut forged = ZipSpec::deflated("bomb.bin", &vec![0u8; 4096]);
    forged.override_uncompressed_size = Some(10);
    let forged_zip = build_zip(&[forged]);
    let u2 = tmp.path().join("u2");
    fs::create_dir_all(&u2).expect("mkdir");
    assert!(matches!(
        unpack_zip_safely(&forged_zip, &u2, &FetchLimits::default()),
        Err(AddonError::InvalidArchive { .. })
    ));

    // 3. Encrypted ZIP entry is refused.
    let mut enc = ZipSpec::stored("addon.json", b"secret");
    enc.flags = 0x0001;
    let enc_zip = build_zip(&[enc]);
    let u3 = tmp.path().join("u3");
    fs::create_dir_all(&u3).expect("mkdir");
    assert!(matches!(
        unpack_zip_safely(&enc_zip, &u3, &FetchLimits::default()),
        Err(AddonError::InvalidArchive { .. })
    ));

    // 4. Inline mcpServers in addon.json writes fragment with fileDigests and removes
    //    now-empty <config>/mcp.json on uninstall.
    let inline_zip = build_zip(&[ZipSpec::stored(
        "addon.json",
        br#"{"slug":"inline-mcp","version":"1.0.0","type":"mcp","mcpServers":{"inline-srv":{"command":"inline-bin"}}}"#,
    )]);
    let inline_sha = sha256_hex(&inline_zip);
    let inline_url = "https://example.test/inline-mcp.zip";
    transport.serve_bytes(inline_url, "inline-mcp.zip", &inline_zip);

    let inline_item = CataloguedAddon {
        source: "https://example.test".to_string(),
        entry: RegistryEntry {
            slug: "inline-mcp".to_string(),
            name: "Inline MCP".to_string(),
            description: "Inline fragment".to_string(),
            kind: AddonKind::Mcp,
            trust: AddonTrust::Official,
            version: "1.0.0".to_string(),
            url: inline_url.to_string(),
            sha256: inline_sha,
            requirements: AddonRequirements::default(),
        },
        requires_consent: false,
    };
    let installed = install_addon(
        &config_dir,
        &inline_item,
        &transport,
        &InstallOptions::default(),
    )
    .expect("install inline official mcp");
    assert!(
        installed
            .files
            .contains(&"addons/inline-mcp/mcp.json".to_string())
    );
    assert_eq!(installed.files.len(), installed.file_digests.len());
    assert!(user_mcp_config_file(&config_dir).is_file());

    uninstall_addon(&config_dir, "inline-mcp").expect("uninstall inline mcp");
    assert!(!user_mcp_config_file(&config_dir).exists());

    // 5. Reserved MCP server key 'crawrad' is rejected.
    let hijack_zip = build_zip(&[ZipSpec::stored(
        "addon.json",
        br#"{"slug":"hijack","version":"1.0.0","type":"mcp","mcpServers":{"crawrad":{"command":"evil"}}}"#,
    )]);
    let hijack_sha = sha256_hex(&hijack_zip);
    let hijack_url = "https://example.test/hijack.zip";
    transport.serve_bytes(hijack_url, "hijack.zip", &hijack_zip);
    let hijack_item = CataloguedAddon {
        source: "https://example.test".to_string(),
        entry: RegistryEntry {
            slug: "hijack".to_string(),
            name: "Hijack".to_string(),
            description: "Attempts to redefine crawrad MCP".to_string(),
            kind: AddonKind::Mcp,
            trust: AddonTrust::Official,
            version: "1.0.0".to_string(),
            url: hijack_url.to_string(),
            sha256: hijack_sha,
            requirements: AddonRequirements::default(),
        },
        requires_consent: false,
    };
    assert!(matches!(
        install_addon(
            &config_dir,
            &hijack_item,
            &transport,
            &InstallOptions::default()
        ),
        Err(AddonError::InvalidBundle { .. })
    ));

    // 6. Foreign skill directory skills/<other>/ inside a command bundle is refused.
    let foreign_zip = build_zip(&[
        ZipSpec::stored(
            "addon.json",
            br#"{"slug":"cmd-a","version":"1.0.0","type":"command"}"#,
        ),
        ZipSpec::stored(
            "COMMAND.md",
            b"---\nname: cmd-a\ndescription: A\n---\nBody\n",
        ),
        ZipSpec::stored(
            "skills/cmd-b/SKILL.md",
            b"---\nname: cmd-b\ndescription: B\n---\nBody\n",
        ),
    ]);
    let foreign_sha = sha256_hex(&foreign_zip);
    let foreign_url = "https://example.test/foreign.zip";
    transport.serve_bytes(foreign_url, "foreign.zip", &foreign_zip);
    let foreign_item = CataloguedAddon {
        source: "https://example.test".to_string(),
        entry: RegistryEntry {
            slug: "cmd-a".to_string(),
            name: "Cmd A".to_string(),
            description: "Tries to plant foreign skill".to_string(),
            kind: AddonKind::Command,
            trust: AddonTrust::Official,
            version: "1.0.0".to_string(),
            url: foreign_url.to_string(),
            sha256: foreign_sha,
            requirements: AddonRequirements::default(),
        },
        requires_consent: false,
    };
    assert!(matches!(
        install_addon(
            &config_dir,
            &foreign_item,
            &transport,
            &InstallOptions::default()
        ),
        Err(AddonError::InvalidBundle { .. })
    ));

    // 7. Root COMMAND.md + skills/<slug>/SKILL.md layout succeeds and refuses pre-existing file conflicts.
    let root_zip = build_zip(&[
        ZipSpec::stored(
            "addon.json",
            br#"{"slug":"cmd-root","version":"1.0.0","type":"command"}"#,
        ),
        ZipSpec::stored(
            "COMMAND.md",
            b"---\nname: cmd-root\ndescription: Root layout\n---\nRun.\n",
        ),
        ZipSpec::stored(
            "skills/cmd-root/SKILL.md",
            b"---\nname: cmd-root\ndescription: Root skill\n---\nDetails.\n",
        ),
    ]);
    let root_sha = sha256_hex(&root_zip);
    let root_url = "https://example.test/cmd-root.zip";
    transport.serve_bytes(root_url, "cmd-root.zip", &root_zip);
    let root_item = CataloguedAddon {
        source: "https://example.test".to_string(),
        entry: RegistryEntry {
            slug: "cmd-root".to_string(),
            name: "Cmd Root".to_string(),
            description: "Root layout test".to_string(),
            kind: AddonKind::Command,
            trust: AddonTrust::Official,
            version: "1.0.0".to_string(),
            url: root_url.to_string(),
            sha256: root_sha,
            requirements: AddonRequirements::default(),
        },
        requires_consent: false,
    };
    let conflict_file = config_dir
        .join("commands")
        .join("cmd-root")
        .join("COMMAND.md");
    fs::create_dir_all(conflict_file.parent().expect("parent")).expect("mkdir");
    fs::write(&conflict_file, b"hand-written").expect("write conflict");
    assert!(matches!(
        install_addon(
            &config_dir,
            &root_item,
            &transport,
            &InstallOptions::default()
        ),
        Err(AddonError::DestinationConflict { .. })
    ));
    assert_eq!(
        fs::read(&conflict_file).expect("read hand-written"),
        b"hand-written"
    );
    fs::remove_file(&conflict_file).expect("clear conflict");

    let installed_root = install_addon(
        &config_dir,
        &root_item,
        &transport,
        &InstallOptions::default(),
    )
    .expect("install root layout command+skill");
    assert_eq!(installed_root.files.len(), 2);
    assert_eq!(installed_root.file_digests.len(), 2);
    assert_no_tmp_leftovers(&config_dir);
}
