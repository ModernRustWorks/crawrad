//! Content-verified installation and management of remote addons from static
//! catalogue repositories (`registry.json` + release ZIP assets).
//!
//! # Security model
//! - Only `https://` URLs are accepted for sources, registries, and artifact downloads.
//! - Every HTTP fetch passes through a single `ureq` agent factory using the workspace
//!   `rustls` + `rustls-graviola` + webpki roots settings, `https_only(true)` across
//!   redirects, an explicit global timeout, and the bare product `User-Agent`
//!   (`CrawRAD-IDE/0.1`) with no user, path, or machine details.
//! - Remote responses are hard-capped on bytes read, not merely on `Content-Length`.
//! - An addon archive is streamed to a temporary file and hashed with `sha2::Sha256`.
//!   Nothing is unpacked until the digest matches the registry entry's `sha256`; a
//!   mismatch immediately deletes the temporary file and aborts.
//! - ZIP extraction rejects absolute paths, drive-prefixed paths, `..` segments,
//!   path escapes, symlink and reparse-point entries, duplicate entries, encrypted
//!   entries, CRC-32 mismatches, and decompressed-size overflows.
//! - `addon.json` inside the archive must agree with the registry entry's `slug`
//!   and `version` (and `type`, when present).
//! - `community` addons that ship runnable code (`mcp`, `tool`) require explicit
//!   caller consent before anything is downloaded or installed.
//! - Every install writes per-file SHA-256 and byte-size entries (`fileDigests`)
//!   into the user-level ledger `<config>/addons/installed.json`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crawrad_mcp::manual::SERVER_SKILL_NAME;
use crawrad_mcp::skills::sha256_hex;
use flate2::Crc;
use flate2::read::DeflateDecoder;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

/// Built-in default catalogue repository URL, shipped enabled on first run.
pub const DEFAULT_CATALOGUE_URL: &str = "https://github.com/ModernRustWorks/Aefos-Addons";

/// Product-only HTTP `User-Agent` header matching workspace conventions.
pub const ADDON_USER_AGENT: &str = "CrawRAD-IDE/0.1";

/// Expected `schema` integer in `registry.json`.
pub const REGISTRY_SCHEMA_VERSION: u32 = 1;

/// Expected `schema` integer in `<config>/addons/sources.json`.
pub const SOURCES_SCHEMA_VERSION: u32 = 1;

/// Expected `schema` integer in `<config>/addons/installed.json`.
pub const LEDGER_SCHEMA_VERSION: u32 = 1;

/// Default timeout for fetching a remote `registry.json`.
pub const DEFAULT_FETCH_TIMEOUT: Duration = Duration::from_secs(15);

/// Default timeout for downloading a remote addon ZIP archive.
pub const DEFAULT_DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(60);

/// Maximum accepted byte length for a single `registry.json` response (2 MiB).
pub const MAX_REGISTRY_BYTES: u64 = 2 * 1024 * 1024;

/// Maximum accepted byte length for a downloaded addon ZIP archive (64 MiB).
pub const MAX_ARCHIVE_BYTES: u64 = 64 * 1024 * 1024;

/// Maximum accepted total decompressed byte count when unpacking a ZIP archive (128 MiB).
pub const MAX_UNPACKED_BYTES: u64 = 128 * 1024 * 1024;

/// Maximum accepted entry count inside a single addon ZIP archive.
pub const MAX_ARCHIVE_ENTRIES: usize = 2048;

/// Maximum byte length of an addon slug.
pub const MAX_SLUG_LEN: usize = 64;

/// Maximum byte length of `addon.json` inside a bundle (256 KiB).
pub const MAX_ADDON_JSON_BYTES: u64 = 256 * 1024;

const MAX_NAME_LEN: usize = 256;
const MAX_DESCRIPTION_LEN: usize = 4096;
const MAX_VERSION_LEN: usize = 64;
const MAX_REQUIREMENT_LEN: usize = 64;
const MAX_REDIRECTS: u32 = 5;
const STREAM_CHUNK_BYTES: usize = 8192;

const ZIP_EOCD_SIG: u32 = 0x0605_4b50;
const ZIP_CD_SIG: u32 = 0x0201_4b50;
const ZIP_LFH_SIG: u32 = 0x0403_4b50;
const ZIP_METHOD_STORED: u16 = 0;
const ZIP_METHOD_DEFLATE: u16 = 8;
const ZIP_UNIX_TYPE_MASK: u32 = 0o170_000;
const ZIP_UNIX_DIR: u32 = 0o040_000;
const ZIP_UNIX_REG: u32 = 0o100_000;
const ZIP_UNIX_SYMLINK: u32 = 0o120_000;
const ZIP_DOS_REPARSE_POINT: u32 = 0x0400;

const WINDOWS_RESERVED_NAMES: &[&str] = &[
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

const RESERVED_MCP_SERVER_KEYS: &[&str] = &["crawrad", "crawrad-ide"];

/// Configurable byte and entry-count bounds applied to untrusted remote payloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FetchLimits {
    pub max_registry_bytes: u64,
    pub max_archive_bytes: u64,
    pub max_unpacked_bytes: u64,
    pub max_archive_entries: usize,
}

impl Default for FetchLimits {
    fn default() -> Self {
        Self {
            max_registry_bytes: MAX_REGISTRY_BYTES,
            max_archive_bytes: MAX_ARCHIVE_BYTES,
            max_unpacked_bytes: MAX_UNPACKED_BYTES,
            max_archive_entries: MAX_ARCHIVE_ENTRIES,
        }
    }
}

/// Top-level kind of an addon declared in `registry.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AddonKind {
    Command,
    Mcp,
    Tool,
}

impl AddonKind {
    /// Returns `true` when this addon kind ships runnable code (`mcp` or `tool`).
    pub fn ships_runnable_code(self) -> bool {
        matches!(self, Self::Mcp | Self::Tool)
    }

    /// Lowercase wire name matching `registry.json` and `addon.json`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Command => "command",
            Self::Mcp => "mcp",
            Self::Tool => "tool",
        }
    }
}

/// Trust tier carried from the catalogue entry through to the ledger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AddonTrust {
    Official,
    Community,
}

impl AddonTrust {
    /// Lowercase wire name matching `registry.json` and `installed.json`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Official => "official",
            Self::Community => "community",
        }
    }
}

/// Compatibility requirements object in a `registry.json` entry.
///
/// Unknown keys (for instance sibling-product version keys such as `aefos_version`)
/// are intentionally ignored rather than treated as errors.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddonRequirements {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crawrad_version: Option<String>,
}

/// Single entry inside a remote `registry.json` document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistryEntry {
    pub slug: String,
    pub name: String,
    pub description: String,
    #[serde(rename = "type")]
    pub kind: AddonKind,
    pub trust: AddonTrust,
    pub version: String,
    pub url: String,
    pub sha256: String,
    pub requirements: AddonRequirements,
}

impl RegistryEntry {
    /// Returns `true` when installing this entry requires explicit user consent
    /// (`community` trust + runnable artifact kind `mcp` or `tool`).
    pub fn requires_explicit_consent(&self) -> bool {
        self.trust == AddonTrust::Community && self.kind.ships_runnable_code()
    }
}

/// Parsed `registry.json` document (`{"schema": 1, "addons": [...]}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistryDocument {
    pub schema: u32,
    pub addons: Vec<RegistryEntry>,
}

/// Configured addon catalogue source stored in `<config>/addons/sources.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddonSource {
    pub url: String,
    pub enabled: bool,
}

impl AddonSource {
    /// Built-in default source, enabled out of the box.
    pub fn default_official() -> Self {
        Self {
            url: DEFAULT_CATALOGUE_URL.to_string(),
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SourcesFile {
    schema: u32,
    sources: Vec<AddonSource>,
}

/// Catalogue entry paired with the source URL it came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CataloguedAddon {
    pub source: String,
    pub entry: RegistryEntry,
    pub requires_consent: bool,
}

/// One participant in a same-slug collision across catalogue sources.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddonCollisionEntry {
    pub source: String,
    pub version: String,
    pub sha256: String,
    pub trust: AddonTrust,
}

/// Explicit collision record when two or more entries share the same `slug`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddonCollision {
    pub slug: String,
    pub entries: Vec<AddonCollisionEntry>,
}

/// Diagnostic recorded when one enabled source could not be fetched or parsed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnavailableSource {
    pub source: String,
    pub registry_url: String,
    pub code: String,
    pub reason: String,
}

/// Union of remote addons gathered across all enabled sources.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddonListing {
    pub addons: Vec<CataloguedAddon>,
    pub collisions: Vec<AddonCollision>,
    pub unavailable_sources: Vec<UnavailableSource>,
}

/// Manifest stored at the root (`addon.json`) of every addon ZIP bundle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddonManifest {
    pub slug: String,
    pub version: String,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<AddonKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(
        rename = "mcpServers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub mcp_servers: Option<Map<String, Value>>,
}

/// Installed artifact classification recorded in `<config>/addons/installed.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ArtifactKind {
    Skill,
    Command,
    Mcp,
    Tool,
}

/// One installed target recorded inside an [`InstalledAddon`] ledger entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledArtifact {
    pub kind: ArtifactKind,
    pub target: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mcp_servers: Vec<String>,
}

/// Per-file SHA-256 digest and byte size recorded on every install.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileDigest {
    pub path: String,
    pub sha256: String,
    pub size: u64,
}

/// Single user-level ledger record in `<config>/addons/installed.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledAddon {
    pub slug: String,
    pub version: String,
    pub trust: AddonTrust,
    pub source: String,
    pub artifacts: Vec<InstalledArtifact>,
    pub files: Vec<String>,
    pub file_digests: Vec<FileDigest>,
    pub sha256: String,
    pub installed_at: String,
}

/// Full user-level ledger stored at `<config>/addons/installed.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstalledLedger {
    pub schema: u32,
    pub addons: Vec<InstalledAddon>,
}

impl Default for InstalledLedger {
    fn default() -> Self {
        Self {
            schema: LEDGER_SCHEMA_VERSION,
            addons: Vec::new(),
        }
    }
}

/// Caller-supplied policy for [`install_addon`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InstallOptions {
    /// Explicit consent to install a `community` addon that ships runnable code
    /// (`mcp` or `tool`). Defaults to `false`.
    pub allow_community_runnable: bool,
    /// Size and entry-count limits enforced during download and ZIP extraction.
    pub limits: FetchLimits,
}

/// Failure modes for addon source management, listing, installation, and removal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddonError {
    ConfigFolderUnavailable,
    InvalidUrl {
        url: String,
        reason: String,
    },
    DuplicateSource {
        url: String,
    },
    SourceNotFound {
        url: String,
    },
    InvalidSlug {
        slug: String,
        reason: String,
    },
    InvalidRegistry {
        reason: String,
    },
    SlugCollision {
        slug: String,
        sources: Vec<String>,
    },
    NotFound {
        slug: String,
    },
    ConsentRequired {
        slug: String,
        version: String,
        kind: AddonKind,
        trust: AddonTrust,
        source: String,
    },
    AlreadyInstalled {
        slug: String,
    },
    NotInstalled {
        slug: String,
    },
    DestinationConflict {
        path: String,
    },
    ResponseTooLarge {
        url: String,
        limit: u64,
        observed: u64,
    },
    Transport {
        url: String,
        reason: String,
    },
    Sha256Mismatch {
        slug: String,
        expected: String,
        actual: String,
    },
    InvalidArchive {
        reason: String,
    },
    ZipPathTraversal {
        entry: String,
        reason: String,
    },
    ZipSymlink {
        entry: String,
    },
    ManifestMismatch {
        field: &'static str,
        expected: String,
        actual: String,
    },
    InvalidBundle {
        slug: String,
        reason: String,
    },
    InvalidLedger {
        path: String,
        reason: String,
    },
    Io {
        path: String,
        reason: String,
    },
}

impl AddonError {
    /// Stable machine-readable error code for diagnostics and reports.
    pub fn code(&self) -> &'static str {
        match self {
            Self::ConfigFolderUnavailable => "addon-config-unavailable",
            Self::InvalidUrl { .. } => "addon-invalid-url",
            Self::DuplicateSource { .. } => "addon-duplicate-source",
            Self::SourceNotFound { .. } => "addon-source-not-found",
            Self::InvalidSlug { .. } => "addon-invalid-slug",
            Self::InvalidRegistry { .. } => "addon-invalid-registry",
            Self::SlugCollision { .. } => "addon-slug-collision",
            Self::NotFound { .. } => "addon-not-found",
            Self::ConsentRequired { .. } => "addon-consent-required",
            Self::AlreadyInstalled { .. } => "addon-already-installed",
            Self::NotInstalled { .. } => "addon-not-installed",
            Self::DestinationConflict { .. } => "addon-destination-conflict",
            Self::ResponseTooLarge { .. } => "addon-response-too-large",
            Self::Transport { .. } => "addon-transport-error",
            Self::Sha256Mismatch { .. } => "addon-sha256-mismatch",
            Self::InvalidArchive { .. } => "addon-invalid-archive",
            Self::ZipPathTraversal { .. } => "addon-zip-path-traversal",
            Self::ZipSymlink { .. } => "addon-zip-symlink",
            Self::ManifestMismatch { .. } => "addon-manifest-mismatch",
            Self::InvalidBundle { .. } => "addon-invalid-bundle",
            Self::InvalidLedger { .. } => "addon-invalid-ledger",
            Self::Io { .. } => "addon-io-error",
        }
    }
}

impl fmt::Display for AddonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConfigFolderUnavailable => {
                write!(f, "IDE configuration folder could not be resolved.")
            }
            Self::InvalidUrl { url, reason } => write!(f, "Invalid addon URL '{url}': {reason}"),
            Self::DuplicateSource { url } => {
                write!(f, "Addon source is already configured: '{url}'.")
            }
            Self::SourceNotFound { url } => write!(f, "Addon source not found: '{url}'."),
            Self::InvalidSlug { slug, reason } => {
                write!(f, "Invalid addon slug '{slug}': {reason}")
            }
            Self::InvalidRegistry { reason } => write!(f, "Invalid addon registry: {reason}"),
            Self::SlugCollision { slug, sources } => write!(
                f,
                "Addon slug collision for '{slug}' across sources ({}). Pass a source filter to select one.",
                sources.join(", ")
            ),
            Self::NotFound { slug } => write!(f, "Addon not found in catalogue: '{slug}'."),
            Self::ConsentRequired {
                slug,
                version,
                kind,
                trust,
                source,
            } => write!(
                f,
                "Explicit consent is required before installing {} {} addon '{}@{}' from '{}'.",
                trust.as_str(),
                kind.as_str(),
                slug,
                version,
                source
            ),
            Self::AlreadyInstalled { slug } => {
                write!(
                    f,
                    "Addon '{slug}' is already installed. Uninstall it first."
                )
            }
            Self::NotInstalled { slug } => write!(f, "Addon '{slug}' is not installed."),
            Self::DestinationConflict { path } => {
                write!(f, "Refusing to overwrite existing destination '{path}'.")
            }
            Self::ResponseTooLarge {
                url,
                limit,
                observed,
            } => write!(
                f,
                "Response from '{url}' exceeds the {limit}-byte limit (observed at least {observed} bytes)."
            ),
            Self::Transport { url, reason } => {
                write!(f, "Source '{url}' is unavailable: {reason}")
            }
            Self::Sha256Mismatch {
                slug,
                expected,
                actual,
            } => write!(
                f,
                "SHA-256 verification failed for addon '{slug}': expected '{expected}', got '{actual}'."
            ),
            Self::InvalidArchive { reason } => write!(f, "Invalid addon ZIP archive: {reason}"),
            Self::ZipPathTraversal { entry, reason } => {
                write!(f, "Refused unsafe ZIP entry '{entry}': {reason}")
            }
            Self::ZipSymlink { entry } => {
                write!(f, "Refused symlink or reparse-point ZIP entry '{entry}'.")
            }
            Self::ManifestMismatch {
                field,
                expected,
                actual,
            } => write!(
                f,
                "Bundle addon.json mismatch for '{field}': expected '{expected}', found '{actual}'."
            ),
            Self::InvalidBundle { slug, reason } => {
                write!(f, "Invalid addon bundle '{slug}': {reason}")
            }
            Self::InvalidLedger { path, reason } => {
                write!(f, "Invalid addon ledger at '{path}': {reason}")
            }
            Self::Io { path, reason } => write!(f, "I/O error at '{path}': {reason}"),
        }
    }
}

impl std::error::Error for AddonError {}

// ---------------------------------------------------------------------------
// Transport seam and single ureq agent factory
// ---------------------------------------------------------------------------

/// Streaming byte transport for already-validated `https://` addon URLs.
///
/// Production code uses [`HttpAddonTransport`]. Tests plug in a local
/// temp-directory transport so no test ever touches the real network.
pub trait AddonTransport {
    /// Opens a readable stream for `url`.
    ///
    /// Implementations may inspect `max_bytes` to abort early (for example via
    /// `Content-Length`); callers still enforce the hard ceiling while reading.
    fn get_stream(&self, url: &str, max_bytes: u64) -> Result<Box<dyn Read>, AddonError>;
}

/// Builds the single `ureq::Agent` for this module using the workspace house TLS
/// settings (`rustls` + `rustls-graviola` + webpki roots), `https_only(true)`
/// across redirects, a global timeout, and the bare product `User-Agent`.
pub(crate) fn build_addon_http_agent(timeout: Duration) -> ureq::Agent {
    let crypto = Arc::new(rustls_graviola::default_provider());
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::Rustls)
        .unversioned_rustls_crypto_provider(crypto)
        .root_certs(ureq::tls::RootCerts::WebPki)
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .https_only(true)
        .max_redirects(MAX_REDIRECTS)
        .timeout_global(Some(timeout))
        .user_agent(ADDON_USER_AGENT)
        .build()
        .new_agent()
}

/// Production HTTPS transport backed by `ureq` 3 and [`build_addon_http_agent`].
pub struct HttpAddonTransport {
    agent: ureq::Agent,
}

impl HttpAddonTransport {
    /// Creates an HTTPS-only transport enforcing `timeout` per request.
    pub fn new(timeout: Duration) -> Self {
        Self {
            agent: build_addon_http_agent(timeout),
        }
    }
}

impl AddonTransport for HttpAddonTransport {
    fn get_stream(&self, url: &str, max_bytes: u64) -> Result<Box<dyn Read>, AddonError> {
        let checked_url = validate_https_url(url)?;
        let response = self
            .agent
            .get(&checked_url)
            .header("User-Agent", ADDON_USER_AGENT)
            .call()
            .map_err(|err| AddonError::Transport {
                url: checked_url.clone(),
                reason: err.to_string(),
            })?;

        if let Some(len) = response
            .headers()
            .get("content-length")
            .and_then(|val| val.to_str().ok())
            .and_then(|val| val.trim().parse::<u64>().ok())
            && len > max_bytes
        {
            return Err(AddonError::ResponseTooLarge {
                url: checked_url,
                limit: max_bytes,
                observed: len,
            });
        }

        Ok(Box::new(response.into_body().into_reader()))
    }
}

// ---------------------------------------------------------------------------
// Config paths
// ---------------------------------------------------------------------------

/// Resolves the default user-level IDE configuration folder (`<config>`).
pub fn default_config_dir() -> Result<PathBuf, AddonError> {
    crawrad_mcp::manual::config_folder().ok_or(AddonError::ConfigFolderUnavailable)
}

/// Returns `<config>/addons`.
pub fn addons_dir(config_dir: &Path) -> PathBuf {
    config_dir.join("addons")
}

/// Returns `<config>/addons/sources.json`.
pub fn sources_file(config_dir: &Path) -> PathBuf {
    addons_dir(config_dir).join("sources.json")
}

/// Returns `<config>/addons/installed.json`.
pub fn ledger_file(config_dir: &Path) -> PathBuf {
    addons_dir(config_dir).join("installed.json")
}

/// Returns `<config>/mcp.json`, where installed `mcp` addons merge their `mcpServers` fragment.
pub fn user_mcp_config_file(config_dir: &Path) -> PathBuf {
    config_dir.join("mcp.json")
}

// ---------------------------------------------------------------------------
// Untrusted-input validation
// ---------------------------------------------------------------------------

/// Validates that `raw` is a well-formed `https://` URL without control
/// characters, whitespace, embedded credentials, or `..` path segments.
pub fn validate_https_url(raw: &str) -> Result<String, AddonError> {
    if raw.is_empty() {
        return Err(AddonError::InvalidUrl {
            url: raw.to_string(),
            reason: "URL must not be empty.".to_string(),
        });
    }
    if raw.chars().any(is_forbidden_url_char) {
        return Err(AddonError::InvalidUrl {
            url: sanitize_for_error(raw),
            reason: "URL contains whitespace, control characters, or illegal delimiters."
                .to_string(),
        });
    }
    let Some(rest) = raw.strip_prefix("https://") else {
        return Err(AddonError::InvalidUrl {
            url: sanitize_for_error(raw),
            reason: "Only 'https://' URLs are accepted.".to_string(),
        });
    };

    let auth_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..auth_end];
    if authority.is_empty() {
        return Err(AddonError::InvalidUrl {
            url: sanitize_for_error(raw),
            reason: "URL host must not be empty.".to_string(),
        });
    }
    if authority.contains('@') {
        return Err(AddonError::InvalidUrl {
            url: sanitize_for_error(raw),
            reason: "Embedded credentials are not allowed in addon URLs.".to_string(),
        });
    }

    validate_authority(raw, authority)?;

    let path_and_tail = &rest[auth_end..];
    let path_end = path_and_tail
        .find(['?', '#'])
        .unwrap_or(path_and_tail.len());
    let path = &path_and_tail[..path_end];
    if path.split('/').any(|seg| seg == "..") {
        return Err(AddonError::InvalidUrl {
            url: sanitize_for_error(raw),
            reason: "URL path must not contain '..' segments.".to_string(),
        });
    }

    Ok(raw.to_string())
}

fn validate_authority(raw: &str, authority: &str) -> Result<(), AddonError> {
    let (host, port_str) = if let Some(after_open) = authority.strip_prefix('[') {
        let Some(close) = after_open.find(']') else {
            return Err(AddonError::InvalidUrl {
                url: sanitize_for_error(raw),
                reason: "Unclosed IPv6 bracket in host.".to_string(),
            });
        };
        let ipv6 = &after_open[..close];
        if ipv6.is_empty() || !ipv6.bytes().all(|b| b.is_ascii_hexdigit() || b == b':') {
            return Err(AddonError::InvalidUrl {
                url: sanitize_for_error(raw),
                reason: "Malformed IPv6 literal in host.".to_string(),
            });
        }
        let tail = &after_open[close + 1..];
        if tail.is_empty() {
            (ipv6, None)
        } else if let Some(port) = tail.strip_prefix(':') {
            (ipv6, Some(port))
        } else {
            return Err(AddonError::InvalidUrl {
                url: sanitize_for_error(raw),
                reason: "Unexpected characters after IPv6 host.".to_string(),
            });
        }
    } else if let Some((h, p)) = authority.rsplit_once(':') {
        (h, Some(p))
    } else {
        (authority, None)
    };

    if host.is_empty()
        || host.starts_with('.')
        || host.ends_with('.')
        || host.contains("..")
        || host.contains(':') && !authority.starts_with('[')
    {
        return Err(AddonError::InvalidUrl {
            url: sanitize_for_error(raw),
            reason: "Malformed URL host.".to_string(),
        });
    }
    if !authority.starts_with('[')
        && !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.')
    {
        return Err(AddonError::InvalidUrl {
            url: sanitize_for_error(raw),
            reason: "Host contains invalid characters.".to_string(),
        });
    }
    if let Some(port) = port_str {
        let parsed: u16 = port.parse().map_err(|_| AddonError::InvalidUrl {
            url: sanitize_for_error(raw),
            reason: "Invalid TCP port in URL.".to_string(),
        })?;
        if parsed == 0 {
            return Err(AddonError::InvalidUrl {
                url: sanitize_for_error(raw),
                reason: "TCP port 0 is not allowed.".to_string(),
            });
        }
    }
    Ok(())
}

fn is_forbidden_url_char(ch: char) -> bool {
    ch.is_control()
        || ch.is_whitespace()
        || matches!(ch, '<' | '>' | '"' | '`' | '{' | '}' | '|' | '\\' | '^')
}

fn sanitize_for_error(raw: &str) -> String {
    raw.chars()
        .take(200)
        .map(|c| if c.is_control() { '?' } else { c })
        .collect()
}

fn canonical_source_url(raw: &str) -> Result<String, AddonError> {
    let trimmed = raw.trim();
    let validated = validate_https_url(trimmed)?;
    Ok(validated.trim_end_matches('/').to_string())
}

/// Resolves a configured catalogue source URL to its raw `registry.json` URL.
///
/// - `https://github.com/<owner>/<repo>` resolves to
///   `https://raw.githubusercontent.com/<owner>/<repo>/main/registry.json`.
/// - A URL whose path already ends with `/registry.json` is returned unchanged.
/// - Any other `https://` URL receives `/registry.json` appended to its path.
pub fn resolve_registry_url(source_url: &str) -> Result<String, AddonError> {
    let checked = validate_https_url(source_url.trim())?;
    let (without_frag, _) = checked.split_once('#').unwrap_or((&checked, ""));
    let (base_raw, query) = match without_frag.split_once('?') {
        Some((b, q)) => (b.trim_end_matches('/'), Some(q)),
        None => (without_frag.trim_end_matches('/'), None),
    };

    if query.is_none()
        && let Some(gh_path) = base_raw.strip_prefix("https://github.com/")
    {
        let parts: Vec<&str> = gh_path.split('/').collect();
        if parts.len() == 2 {
            let owner = parts[0];
            let repo = parts[1].strip_suffix(".git").unwrap_or(parts[1]);
            if is_safe_repo_segment(owner) && is_safe_repo_segment(repo) {
                return validate_https_url(&format!(
                    "https://raw.githubusercontent.com/{owner}/{repo}/main/registry.json"
                ));
            }
        }
    }

    let resolved = if base_raw.ends_with("/registry.json") {
        base_raw.to_string()
    } else {
        format!("{base_raw}/registry.json")
    };
    let with_query = match query {
        Some(q) => format!("{resolved}?{q}"),
        None => resolved,
    };
    validate_https_url(&with_query)
}

fn is_safe_repo_segment(seg: &str) -> bool {
    !seg.is_empty()
        && seg != "."
        && seg != ".."
        && seg
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

/// Validates that `slug` is a plain lowercase ASCII identifier (`a-z`, `0-9`, `-`)
/// safe to use directly as a directory name across all supported platforms.
pub fn validate_slug(slug: &str) -> Result<(), AddonError> {
    if slug.is_empty() {
        return Err(AddonError::InvalidSlug {
            slug: slug.to_string(),
            reason: "Slug must not be empty.".to_string(),
        });
    }
    if slug.len() > MAX_SLUG_LEN {
        return Err(AddonError::InvalidSlug {
            slug: sanitize_for_error(slug),
            reason: format!("Slug exceeds {MAX_SLUG_LEN} characters."),
        });
    }
    if !slug
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err(AddonError::InvalidSlug {
            slug: sanitize_for_error(slug),
            reason: "Slug may contain only lowercase ASCII letters, digits, and hyphens."
                .to_string(),
        });
    }
    if slug.starts_with('-') || slug.ends_with('-') {
        return Err(AddonError::InvalidSlug {
            slug: slug.to_string(),
            reason: "Slug must not start or end with a hyphen.".to_string(),
        });
    }
    if is_windows_reserved_stem(slug) {
        return Err(AddonError::InvalidSlug {
            slug: slug.to_string(),
            reason: "Slug collides with a reserved OS device name.".to_string(),
        });
    }
    Ok(())
}

fn is_windows_reserved_stem(segment: &str) -> bool {
    let stem = segment.split('.').next().unwrap_or(segment);
    WINDOWS_RESERVED_NAMES
        .iter()
        .any(|reserved| stem.eq_ignore_ascii_case(reserved))
}

fn validate_sha256_hex(raw: &str) -> Result<String, AddonError> {
    if raw.len() != 64 || !raw.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(AddonError::InvalidRegistry {
            reason: format!(
                "Invalid sha256 digest '{}': expected exactly 64 ASCII hex characters.",
                sanitize_for_error(raw)
            ),
        });
    }
    Ok(raw.to_ascii_lowercase())
}

fn validate_version(raw: &str) -> Result<(), AddonError> {
    if raw.is_empty() || raw.len() > MAX_VERSION_LEN {
        return Err(AddonError::InvalidRegistry {
            reason: format!("Version must be 1..={MAX_VERSION_LEN} characters."),
        });
    }
    if raw.contains("..")
        || !raw.bytes().all(|b| {
            b.is_ascii_graphic()
                && !matches!(
                    b,
                    b'/' | b'\\' | b':' | b'*' | b'?' | b'"' | b'<' | b'>' | b'|'
                )
        })
    {
        return Err(AddonError::InvalidRegistry {
            reason: format!(
                "Version '{}' contains disallowed characters.",
                sanitize_for_error(raw)
            ),
        });
    }
    Ok(())
}

fn validate_text_field(
    field: &str,
    value: &str,
    max_len: usize,
    allow_empty: bool,
) -> Result<(), AddonError> {
    if !allow_empty && value.trim().is_empty() {
        return Err(AddonError::InvalidRegistry {
            reason: format!("Field '{field}' must not be empty."),
        });
    }
    if value.len() > max_len {
        return Err(AddonError::InvalidRegistry {
            reason: format!("Field '{field}' exceeds {max_len} bytes."),
        });
    }
    if value.chars().any(char::is_control) {
        return Err(AddonError::InvalidRegistry {
            reason: format!("Field '{field}' contains control characters."),
        });
    }
    Ok(())
}

fn validate_registry_entry(entry: &mut RegistryEntry) -> Result<(), AddonError> {
    validate_slug(&entry.slug)?;
    validate_text_field("name", &entry.name, MAX_NAME_LEN, false)?;
    validate_text_field("description", &entry.description, MAX_DESCRIPTION_LEN, true)?;
    validate_version(&entry.version)?;
    validate_https_url(&entry.url)?;
    entry.sha256 = validate_sha256_hex(&entry.sha256)?;
    if let Some(ref req) = entry.requirements.crawrad_version {
        validate_text_field(
            "requirements.crawrad_version",
            req,
            MAX_REQUIREMENT_LEN,
            false,
        )?;
    }
    Ok(())
}

/// Parses and validates an untrusted `registry.json` byte slice.
pub fn parse_registry_json(bytes: &[u8]) -> Result<RegistryDocument, AddonError> {
    let text = std::str::from_utf8(bytes).map_err(|err| AddonError::InvalidRegistry {
        reason: format!("Registry is not valid UTF-8: {err}"),
    })?;
    let mut doc: RegistryDocument =
        serde_json::from_str(text).map_err(|err| AddonError::InvalidRegistry {
            reason: format!("Registry does not match expected schema: {err}"),
        })?;
    if doc.schema != REGISTRY_SCHEMA_VERSION {
        return Err(AddonError::InvalidRegistry {
            reason: format!(
                "Unsupported registry schema version {}; expected {REGISTRY_SCHEMA_VERSION}.",
                doc.schema
            ),
        });
    }
    for entry in &mut doc.addons {
        validate_registry_entry(entry)?;
    }
    Ok(doc)
}

fn constant_time_eq_ascii(left: &str, right: &str) -> bool {
    let a = left.as_bytes();
    let b = right.as_bytes();
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

// ---------------------------------------------------------------------------
// 1. Sources (<config>/addons/sources.json)
// ---------------------------------------------------------------------------

/// Lists configured addon sources from `<config>/addons/sources.json`.
///
/// When `sources.json` does not exist yet, returns the built-in default source
/// (`DEFAULT_CATALOGUE_URL`) enabled.
pub fn list_sources(config_dir: &Path) -> Result<Vec<AddonSource>, AddonError> {
    let path = sources_file(config_dir);
    if !path.is_file() {
        return Ok(vec![AddonSource::default_official()]);
    }
    let raw = fs::read_to_string(&path).map_err(|err| io_err(&path, err))?;
    let parsed: SourcesFile =
        serde_json::from_str(&raw).map_err(|err| AddonError::InvalidLedger {
            path: path.display().to_string(),
            reason: format!("Malformed sources.json: {err}"),
        })?;
    if parsed.schema != SOURCES_SCHEMA_VERSION {
        return Err(AddonError::InvalidLedger {
            path: path.display().to_string(),
            reason: format!(
                "Unsupported sources.json schema {}; expected {SOURCES_SCHEMA_VERSION}.",
                parsed.schema
            ),
        });
    }
    for src in &parsed.sources {
        validate_https_url(&src.url)?;
    }
    Ok(parsed.sources)
}

/// Persists `sources` atomically to `<config>/addons/sources.json`.
fn save_sources(config_dir: &Path, sources: &[AddonSource]) -> Result<(), AddonError> {
    let path = sources_file(config_dir);
    let doc = SourcesFile {
        schema: SOURCES_SCHEMA_VERSION,
        sources: sources.to_vec(),
    };
    write_json_atomic(&path, &doc)
}

/// Adds an `https://` catalogue source (enabled by default) and saves `sources.json`.
pub fn add_source(config_dir: &Path, url: &str) -> Result<Vec<AddonSource>, AddonError> {
    let normalized = canonical_source_url(url)?;
    let mut sources = list_sources(config_dir)?;
    if sources
        .iter()
        .any(|s| canonical_source_url(&s.url).is_ok_and(|existing| existing == normalized))
    {
        return Err(AddonError::DuplicateSource { url: normalized });
    }
    sources.push(AddonSource {
        url: normalized,
        enabled: true,
    });
    save_sources(config_dir, &sources)?;
    Ok(sources)
}

/// Removes a configured catalogue source matching `url` and saves `sources.json`.
pub fn remove_source(config_dir: &Path, url: &str) -> Result<Vec<AddonSource>, AddonError> {
    let normalized = canonical_source_url(url)?;
    let mut sources = list_sources(config_dir)?;
    let before = sources.len();
    sources.retain(|s| canonical_source_url(&s.url).is_ok_and(|existing| existing != normalized));
    if sources.len() == before {
        return Err(AddonError::SourceNotFound { url: normalized });
    }
    save_sources(config_dir, &sources)?;
    Ok(sources)
}

/// Enables or disables a configured catalogue source and saves `sources.json`.
pub fn set_source_enabled(
    config_dir: &Path,
    url: &str,
    enabled: bool,
) -> Result<Vec<AddonSource>, AddonError> {
    let normalized = canonical_source_url(url)?;
    let mut sources = list_sources(config_dir)?;
    let Some(target) = sources
        .iter_mut()
        .find(|s| canonical_source_url(&s.url).is_ok_and(|existing| existing == normalized))
    else {
        return Err(AddonError::SourceNotFound { url: normalized });
    };
    target.enabled = enabled;
    save_sources(config_dir, &sources)?;
    Ok(sources)
}

/// Convenience wrapper for [`list_sources`] using [`default_config_dir`].
pub fn list_sources_default() -> Result<Vec<AddonSource>, AddonError> {
    let dir = default_config_dir()?;
    list_sources(&dir)
}

// ---------------------------------------------------------------------------
// 2. Listing across enabled sources
// ---------------------------------------------------------------------------

/// Fetches every enabled source's `registry.json`, parses it under strict bounds,
/// and returns the union tagged by origin source.
///
/// A dead, oversized, or malformed source is reported under `unavailable_sources`
/// and never prevents remaining sources from listing. Same-slug entries across
/// sources are preserved and explicitly recorded in `collisions`.
pub fn list_remote_addons(
    config_dir: &Path,
    transport: &dyn AddonTransport,
    limits: &FetchLimits,
) -> Result<AddonListing, AddonError> {
    let sources = list_sources(config_dir)?;
    Ok(list_remote_addons_from_sources(&sources, transport, limits))
}

/// Same as [`list_remote_addons`] for an explicit slice of [`AddonSource`] items.
pub fn list_remote_addons_from_sources(
    sources: &[AddonSource],
    transport: &dyn AddonTransport,
    limits: &FetchLimits,
) -> AddonListing {
    let mut addons = Vec::new();
    let mut unavailable_sources = Vec::new();

    for source in sources.iter().filter(|s| s.enabled) {
        let registry_url = match resolve_registry_url(&source.url) {
            Ok(url) => url,
            Err(err) => {
                unavailable_sources.push(UnavailableSource {
                    source: source.url.clone(),
                    registry_url: String::new(),
                    code: err.code().to_string(),
                    reason: err.to_string(),
                });
                continue;
            }
        };

        let bytes = match fetch_bounded_bytes(transport, &registry_url, limits.max_registry_bytes) {
            Ok(b) => b,
            Err(err) => {
                unavailable_sources.push(UnavailableSource {
                    source: source.url.clone(),
                    registry_url,
                    code: err.code().to_string(),
                    reason: err.to_string(),
                });
                continue;
            }
        };

        match parse_registry_json(&bytes) {
            Ok(doc) => {
                for entry in doc.addons {
                    let requires_consent = entry.requires_explicit_consent();
                    addons.push(CataloguedAddon {
                        source: source.url.clone(),
                        entry,
                        requires_consent,
                    });
                }
            }
            Err(err) => {
                unavailable_sources.push(UnavailableSource {
                    source: source.url.clone(),
                    registry_url,
                    code: err.code().to_string(),
                    reason: err.to_string(),
                });
            }
        }
    }

    let mut by_slug: BTreeMap<String, Vec<AddonCollisionEntry>> = BTreeMap::new();
    for item in &addons {
        by_slug
            .entry(item.entry.slug.clone())
            .or_default()
            .push(AddonCollisionEntry {
                source: item.source.clone(),
                version: item.entry.version.clone(),
                sha256: item.entry.sha256.clone(),
                trust: item.entry.trust,
            });
    }

    let collisions = by_slug
        .into_iter()
        .filter(|(_, entries)| entries.len() > 1)
        .map(|(slug, entries)| AddonCollision { slug, entries })
        .collect();

    AddonListing {
        addons,
        collisions,
        unavailable_sources,
    }
}

/// Resolves one catalogued addon by `slug`, refusing ambiguous collisions unless
/// `source_filter` disambiguates a single source.
pub fn resolve_catalogued_addon<'a>(
    listing: &'a AddonListing,
    slug: &str,
    source_filter: Option<&str>,
) -> Result<&'a CataloguedAddon, AddonError> {
    validate_slug(slug)?;
    let filter_norm = match source_filter {
        Some(raw) => Some(canonical_source_url(raw)?),
        None => None,
    };

    let matches: Vec<&CataloguedAddon> = listing
        .addons
        .iter()
        .filter(|item| item.entry.slug == slug)
        .filter(|item| match &filter_norm {
            Some(wanted) => canonical_source_url(&item.source).is_ok_and(|src| src == *wanted),
            None => true,
        })
        .collect();

    match matches.len() {
        0 => Err(AddonError::NotFound {
            slug: slug.to_string(),
        }),
        1 => Ok(matches[0]),
        _ => Err(AddonError::SlugCollision {
            slug: slug.to_string(),
            sources: matches.iter().map(|m| m.source.clone()).collect(),
        }),
    }
}

/// Convenience wrapper for [`list_remote_addons`] using [`default_config_dir`]
/// and [`HttpAddonTransport`] with [`DEFAULT_FETCH_TIMEOUT`].
pub fn list_remote_addons_default() -> Result<AddonListing, AddonError> {
    let dir = default_config_dir()?;
    let transport = HttpAddonTransport::new(DEFAULT_FETCH_TIMEOUT);
    list_remote_addons(&dir, &transport, &FetchLimits::default())
}

fn fetch_bounded_bytes(
    transport: &dyn AddonTransport,
    url: &str,
    max_bytes: u64,
) -> Result<Vec<u8>, AddonError> {
    let checked = validate_https_url(url)?;
    let mut reader = transport.get_stream(&checked, max_bytes)?;
    let mut out = Vec::new();
    let mut buf = [0u8; STREAM_CHUNK_BYTES];
    let mut total: u64 = 0;

    loop {
        let read = reader.read(&mut buf).map_err(|err| AddonError::Transport {
            url: checked.clone(),
            reason: err.to_string(),
        })?;
        if read == 0 {
            break;
        }
        total = total.saturating_add(read as u64);
        if total > max_bytes {
            return Err(AddonError::ResponseTooLarge {
                url: checked,
                limit: max_bytes,
                observed: total,
            });
        }
        out.extend_from_slice(&buf[..read]);
    }

    Ok(out)
}

// ---------------------------------------------------------------------------
// 3. Verified download, safe ZIP unpack, install, and uninstall
// ---------------------------------------------------------------------------

/// Reads the user-level addon ledger at `<config>/addons/installed.json`.
pub fn read_ledger(config_dir: &Path) -> Result<InstalledLedger, AddonError> {
    let path = ledger_file(config_dir);
    if !path.is_file() {
        return Ok(InstalledLedger::default());
    }
    let raw = fs::read_to_string(&path).map_err(|err| io_err(&path, err))?;
    let ledger: InstalledLedger =
        serde_json::from_str(&raw).map_err(|err| AddonError::InvalidLedger {
            path: path.display().to_string(),
            reason: format!("Malformed installed.json: {err}"),
        })?;
    if ledger.schema != LEDGER_SCHEMA_VERSION {
        return Err(AddonError::InvalidLedger {
            path: path.display().to_string(),
            reason: format!(
                "Unsupported installed.json schema {}; expected {LEDGER_SCHEMA_VERSION}.",
                ledger.schema
            ),
        });
    }
    Ok(ledger)
}

/// Lists all installed addons recorded in `<config>/addons/installed.json`.
pub fn list_installed(config_dir: &Path) -> Result<Vec<InstalledAddon>, AddonError> {
    Ok(read_ledger(config_dir)?.addons)
}

/// Returns the ledger entry for `slug`, if installed.
pub fn get_installed(config_dir: &Path, slug: &str) -> Result<Option<InstalledAddon>, AddonError> {
    validate_slug(slug)?;
    Ok(read_ledger(config_dir)?
        .addons
        .into_iter()
        .find(|entry| entry.slug == slug))
}

fn save_ledger(config_dir: &Path, mut ledger: InstalledLedger) -> Result<(), AddonError> {
    ledger.addons.sort_by(|a, b| a.slug.cmp(&b.slug));
    let path = ledger_file(config_dir);
    write_json_atomic(&path, &ledger)
}

/// Downloads, SHA-256 verifies, safely unpacks, validates `addon.json`, installs
/// payload files by artifact kind, and records the install (including per-file
/// `fileDigests`) in `<config>/addons/installed.json`.
///
/// Nothing is unpacked before the downloaded ZIP's SHA-256 matches `catalogued.entry.sha256`.
/// Any failure deletes temporary files and rolls back partial writes.
pub fn install_addon(
    config_dir: &Path,
    catalogued: &CataloguedAddon,
    transport: &dyn AddonTransport,
    options: &InstallOptions,
) -> Result<InstalledAddon, AddonError> {
    let source_url = validate_https_url(catalogued.source.trim())?;
    let mut entry = catalogued.entry.clone();
    validate_registry_entry(&mut entry)?;

    if entry.requires_explicit_consent() && !options.allow_community_runnable {
        return Err(AddonError::ConsentRequired {
            slug: entry.slug,
            version: entry.version,
            kind: entry.kind,
            trust: entry.trust,
            source: source_url,
        });
    }

    let mut ledger = read_ledger(config_dir)?;
    if ledger.addons.iter().any(|item| item.slug == entry.slug) {
        return Err(AddonError::AlreadyInstalled { slug: entry.slug });
    }

    let tmp_root = addons_dir(config_dir).join(".tmp");
    fs::create_dir_all(&tmp_root).map_err(|err| io_err(&tmp_root, err))?;
    let _tmp_root_cleanup = EmptyDirCleanup(tmp_root.clone());

    let run_id = uuid::Uuid::new_v4();
    let zip_path = tmp_root.join(format!("download-{run_id}.zip.part"));
    let mut zip_guard = TempFileGuard::new(zip_path.clone());

    // Step 1 & 2: download into temp file bounded in size, then verify SHA-256
    // BEFORE creating any unpack directory or touching ZIP bytes.
    let (mut zip_file, zip_len, actual_sha256) = download_to_temp_and_hash(
        transport,
        &entry.url,
        &zip_path,
        options.limits.max_archive_bytes,
    )?;

    if !constant_time_eq_ascii(&actual_sha256, &entry.sha256) {
        drop(zip_file);
        zip_guard.remove_now();
        return Err(AddonError::Sha256Mismatch {
            slug: entry.slug,
            expected: entry.sha256,
            actual: actual_sha256,
        });
    }

    // Read verified bytes straight from the already-open file handle to eliminate TOCTOU.
    zip_file
        .seek(SeekFrom::Start(0))
        .map_err(|err| io_err(&zip_path, err))?;
    let mut verified_zip_bytes = Vec::with_capacity(usize::try_from(zip_len).unwrap_or(0));
    zip_file
        .read_to_end(&mut verified_zip_bytes)
        .map_err(|err| io_err(&zip_path, err))?;
    drop(zip_file);
    zip_guard.remove_now();

    if verified_zip_bytes.len() as u64 != zip_len {
        return Err(AddonError::InvalidArchive {
            reason: "Downloaded archive length changed after verification.".to_string(),
        });
    }

    // Step 3: unpack into a dedicated temp directory with strict path and symlink checks.
    let unpack_dir = tmp_root.join(format!("unpack-{run_id}"));
    fs::create_dir_all(&unpack_dir).map_err(|err| io_err(&unpack_dir, err))?;
    let _unpack_guard = TempDirGuard::new(unpack_dir.clone());

    let unpacked = unpack_zip_safely(&verified_zip_bytes, &unpack_dir, &options.limits)?;

    // Step 4: read and verify addon.json matches registry entry.
    let manifest = read_and_verify_manifest(&unpack_dir, &entry)?;

    // Step 5: stage destination plan, verify no collisions, and commit with rollback protection.
    let plan = build_install_plan(config_dir, &unpack_dir, &entry, &manifest, &unpacked)?;
    verify_plan_destinations_free(config_dir, &plan)?;

    let mut rollback = InstallRollback::default();
    let committed = execute_install_plan(config_dir, &plan, &mut rollback)?;

    // Step 6: write user-level ledger with per-file digests.
    let record = InstalledAddon {
        slug: entry.slug,
        version: entry.version,
        trust: entry.trust,
        source: source_url,
        artifacts: committed.artifacts,
        files: committed.files,
        file_digests: committed.file_digests,
        sha256: entry.sha256,
        installed_at: format_utc_now(),
    };

    ledger.addons.push(record.clone());
    save_ledger(config_dir, ledger)?;
    rollback.disarm();

    Ok(record)
}

/// Removes an installed addon: deletes strictly the files recorded in the ledger,
/// strips only the addon's merged `mcpServers` keys from `<config>/mcp.json`,
/// prunes empty addon directories, and removes the ledger entry.
pub fn uninstall_addon(config_dir: &Path, slug: &str) -> Result<InstalledAddon, AddonError> {
    validate_slug(slug)?;
    let mut ledger = read_ledger(config_dir)?;
    let Some(pos) = ledger.addons.iter().position(|item| item.slug == slug) else {
        return Err(AddonError::NotInstalled {
            slug: slug.to_string(),
        });
    };
    let entry = ledger.addons[pos].clone();

    let ledger_path = ledger_file(config_dir);
    let canon_config = if config_dir.exists() {
        Some(fs::canonicalize(config_dir).map_err(|err| io_err(config_dir, err))?)
    } else {
        None
    };

    // Validate every recorded path before removing anything.
    let mut targets: Vec<(PathBuf, PathBuf)> = Vec::with_capacity(entry.files.len());
    for rel in &entry.files {
        let (root_name, rel_path) = validate_ledger_file_path(rel, &entry.slug, &ledger_path)?;
        let full = config_dir.join(&rel_path);
        match fs::symlink_metadata(&full) {
            Ok(meta) => {
                if meta.file_type().is_symlink() {
                    return Err(AddonError::InvalidLedger {
                        path: ledger_path.display().to_string(),
                        reason: format!("Refusing to remove symlink recorded at '{rel}'."),
                    });
                }
                if !meta.file_type().is_file() {
                    return Err(AddonError::InvalidLedger {
                        path: ledger_path.display().to_string(),
                        reason: format!("Recorded ledger entry '{rel}' is not a regular file."),
                    });
                }
                if let Some(ref canon_root) = canon_config {
                    let canon_file = fs::canonicalize(&full).map_err(|err| io_err(&full, err))?;
                    if !canon_file.starts_with(canon_root) {
                        return Err(AddonError::InvalidLedger {
                            path: ledger_path.display().to_string(),
                            reason: format!(
                                "Recorded ledger file '{rel}' escapes configuration root."
                            ),
                        });
                    }
                }
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(io_err(&full, err)),
        }
        let stop_dir = config_dir.join(root_name);
        targets.push((full, stop_dir));
    }

    for (file_path, stop_dir) in &targets {
        match fs::remove_file(file_path) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(io_err(file_path, err)),
        }
        prune_empty_ancestors(file_path.parent(), stop_dir);
    }

    let mcp_keys_to_remove: Vec<String> = entry
        .artifacts
        .iter()
        .filter(|art| art.kind == ArtifactKind::Mcp)
        .flat_map(|art| art.mcp_servers.iter().cloned())
        .collect();
    if !mcp_keys_to_remove.is_empty() {
        remove_mcp_servers_from_config(config_dir, &mcp_keys_to_remove)?;
    }

    ledger.addons.remove(pos);
    save_ledger(config_dir, ledger)?;
    Ok(entry)
}

/// Convenience wrapper for [`install_addon`] using [`default_config_dir`]
/// and [`HttpAddonTransport`] with [`DEFAULT_DOWNLOAD_TIMEOUT`].
pub fn install_addon_default(
    catalogued: &CataloguedAddon,
    options: &InstallOptions,
) -> Result<InstalledAddon, AddonError> {
    let dir = default_config_dir()?;
    let transport = HttpAddonTransport::new(DEFAULT_DOWNLOAD_TIMEOUT);
    install_addon(&dir, catalogued, &transport, options)
}

/// Convenience wrapper for [`uninstall_addon`] using [`default_config_dir`].
pub fn uninstall_addon_default(slug: &str) -> Result<InstalledAddon, AddonError> {
    let dir = default_config_dir()?;
    uninstall_addon(&dir, slug)
}

fn download_to_temp_and_hash(
    transport: &dyn AddonTransport,
    url: &str,
    dest_path: &Path,
    max_bytes: u64,
) -> Result<(File, u64, String), AddonError> {
    let checked = validate_https_url(url)?;
    let mut reader = transport.get_stream(&checked, max_bytes)?;
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(dest_path)
        .map_err(|err| io_err(dest_path, err))?;

    let mut hasher = Sha256::new();
    let mut buf = [0u8; STREAM_CHUNK_BYTES];
    let mut total: u64 = 0;

    loop {
        let read = reader.read(&mut buf).map_err(|err| AddonError::Transport {
            url: checked.clone(),
            reason: err.to_string(),
        })?;
        if read == 0 {
            break;
        }
        total = total.saturating_add(read as u64);
        if total > max_bytes {
            return Err(AddonError::ResponseTooLarge {
                url: checked,
                limit: max_bytes,
                observed: total,
            });
        }
        file.write_all(&buf[..read])
            .map_err(|err| io_err(dest_path, err))?;
        hasher.update(&buf[..read]);
    }

    file.flush().map_err(|err| io_err(dest_path, err))?;
    let digest = format_sha256_bytes(&hasher.finalize());
    Ok((file, total, digest))
}

fn format_sha256_bytes(bytes: &[u8]) -> String {
    let mut hex = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

// ---------------------------------------------------------------------------
// Safe pure-Rust ZIP unpacker (Stored + Deflate)
// ---------------------------------------------------------------------------

struct UnpackedArchive {
    /// Forward-slash relative paths of all extracted regular files, sorted.
    files: Vec<String>,
    #[cfg(unix)]
    executable_files: BTreeSet<String>,
}

struct CentralDirEntry<'a> {
    raw_name: &'a str,
    rel_path: PathBuf,
    norm_slash: String,
    is_dir: bool,
    method: u16,
    crc32: u32,
    compressed_size: u32,
    uncompressed_size: u32,
    local_header_offset: u32,
    #[cfg(unix)]
    is_executable: bool,
}

fn unpack_zip_safely(
    data: &[u8],
    dest_dir: &Path,
    limits: &FetchLimits,
) -> Result<UnpackedArchive, AddonError> {
    let eocd_pos = find_eocd(data)?;
    let disk_num = read_u16_le(data, eocd_pos + 4)?;
    let cd_start_disk = read_u16_le(data, eocd_pos + 6)?;
    let entries_on_disk = read_u16_le(data, eocd_pos + 8)?;
    let total_entries = read_u16_le(data, eocd_pos + 10)?;
    let cd_size = read_u32_le(data, eocd_pos + 12)?;
    let cd_offset = read_u32_le(data, eocd_pos + 16)?;

    if disk_num != 0 || cd_start_disk != 0 || entries_on_disk != total_entries {
        return Err(AddonError::InvalidArchive {
            reason: "Multi-disk ZIP archives are not supported.".to_string(),
        });
    }
    if total_entries == u16::MAX || cd_size == u32::MAX || cd_offset == u32::MAX {
        return Err(AddonError::InvalidArchive {
            reason: "ZIP64 archives are not supported.".to_string(),
        });
    }
    let entry_count = usize::from(total_entries);
    if entry_count > limits.max_archive_entries {
        return Err(AddonError::InvalidArchive {
            reason: format!(
                "ZIP archive contains {entry_count} entries, exceeding the limit of {}.",
                limits.max_archive_entries
            ),
        });
    }

    let cd_start = cd_offset as usize;
    let cd_end =
        cd_start
            .checked_add(cd_size as usize)
            .ok_or_else(|| AddonError::InvalidArchive {
                reason: "ZIP central directory range overflow.".to_string(),
            })?;
    if cd_end > eocd_pos {
        return Err(AddonError::InvalidArchive {
            reason: "ZIP central directory extends past end-of-central-directory record."
                .to_string(),
        });
    }

    let mut entries = Vec::with_capacity(entry_count);
    let mut seen_files: BTreeSet<String> = BTreeSet::new();
    let mut seen_dirs: BTreeSet<String> = BTreeSet::new();
    let mut declared_total: u64 = 0;
    let mut cursor = cd_start;

    for _ in 0..entry_count {
        if cursor + 46 > cd_end {
            return Err(AddonError::InvalidArchive {
                reason: "Truncated ZIP central directory header.".to_string(),
            });
        }
        let sig = read_u32_le(data, cursor)?;
        if sig != ZIP_CD_SIG {
            return Err(AddonError::InvalidArchive {
                reason: "Invalid ZIP central directory entry signature.".to_string(),
            });
        }

        let version_made_by = read_u16_le(data, cursor + 4)?;
        let host_os = version_made_by >> 8;
        let flags = read_u16_le(data, cursor + 8)?;
        let method = read_u16_le(data, cursor + 10)?;
        let crc32 = read_u32_le(data, cursor + 16)?;
        let compressed_size = read_u32_le(data, cursor + 20)?;
        let uncompressed_size = read_u32_le(data, cursor + 24)?;
        let name_len = usize::from(read_u16_le(data, cursor + 28)?);
        let extra_len = usize::from(read_u16_le(data, cursor + 30)?);
        let comment_len = usize::from(read_u16_le(data, cursor + 32)?);
        let external_attrs = read_u32_le(data, cursor + 38)?;
        let local_header_offset = read_u32_le(data, cursor + 42)?;

        let name_start = cursor + 46;
        let name_end =
            name_start
                .checked_add(name_len)
                .ok_or_else(|| AddonError::InvalidArchive {
                    reason: "ZIP entry filename length overflow.".to_string(),
                })?;
        let next_cursor = name_end
            .checked_add(extra_len)
            .and_then(|v| v.checked_add(comment_len))
            .ok_or_else(|| AddonError::InvalidArchive {
                reason: "ZIP central directory record overflow.".to_string(),
            })?;
        if next_cursor > cd_end {
            return Err(AddonError::InvalidArchive {
                reason: "ZIP central directory entry extends past directory end.".to_string(),
            });
        }

        let raw_name = std::str::from_utf8(&data[name_start..name_end]).map_err(|_| {
            AddonError::InvalidArchive {
                reason: "ZIP entry name is not valid UTF-8.".to_string(),
            }
        })?;

        if flags & 0x0001 != 0 {
            return Err(AddonError::InvalidArchive {
                reason: format!("Encrypted ZIP entry '{raw_name}' is not allowed."),
            });
        }
        if compressed_size == u32::MAX
            || uncompressed_size == u32::MAX
            || local_header_offset == u32::MAX
        {
            return Err(AddonError::InvalidArchive {
                reason: format!("ZIP64 entry '{raw_name}' is not supported."),
            });
        }

        let unix_mode = (external_attrs >> 16) & 0xFFFF;
        let unix_type = unix_mode & ZIP_UNIX_TYPE_MASK;
        if unix_type == ZIP_UNIX_SYMLINK {
            return Err(AddonError::ZipSymlink {
                entry: sanitize_for_error(raw_name),
            });
        }
        if unix_type != 0 && unix_type != ZIP_UNIX_REG && unix_type != ZIP_UNIX_DIR {
            return Err(AddonError::InvalidArchive {
                reason: format!(
                    "ZIP entry '{}' has unsupported special file mode 0o{unix_type:o}.",
                    sanitize_for_error(raw_name)
                ),
            });
        }
        let dos_attrs = external_attrs & 0xFFFF;
        if matches!(host_os, 0 | 10 | 11 | 14) && (dos_attrs & ZIP_DOS_REPARSE_POINT != 0) {
            return Err(AddonError::ZipSymlink {
                entry: sanitize_for_error(raw_name),
            });
        }

        let is_dir_hint =
            raw_name.ends_with('/') || raw_name.ends_with('\\') || unix_type == ZIP_UNIX_DIR;
        let (rel_path, norm_slash) = sanitize_zip_entry_path(raw_name, is_dir_hint)?;

        if norm_slash.is_empty() {
            // Harmless root directory marker such as `./`.
            cursor = next_cursor;
            continue;
        }

        if is_dir_hint {
            if seen_files.contains(&norm_slash) {
                return Err(AddonError::InvalidArchive {
                    reason: format!(
                        "ZIP entry '{norm_slash}' conflicts with a file of the same name."
                    ),
                });
            }
            seen_dirs.insert(norm_slash.clone());
        } else {
            if !seen_files.insert(norm_slash.clone()) {
                return Err(AddonError::InvalidArchive {
                    reason: format!("Duplicate ZIP entry '{norm_slash}'."),
                });
            }
            if seen_dirs.contains(&norm_slash) {
                return Err(AddonError::InvalidArchive {
                    reason: format!(
                        "ZIP entry '{norm_slash}' conflicts with a directory of the same name."
                    ),
                });
            }
            // Record all implicit parent directories so later files cannot collide with them.
            let mut prefix = String::new();
            let segments: Vec<&str> = norm_slash.split('/').collect();
            for seg in &segments[..segments.len().saturating_sub(1)] {
                if !prefix.is_empty() {
                    prefix.push('/');
                }
                prefix.push_str(seg);
                if seen_files.contains(&prefix) {
                    return Err(AddonError::InvalidArchive {
                        reason: format!("ZIP entry '{norm_slash}' passes through file '{prefix}'."),
                    });
                }
                seen_dirs.insert(prefix.clone());
            }

            if method != ZIP_METHOD_STORED && method != ZIP_METHOD_DEFLATE {
                return Err(AddonError::InvalidArchive {
                    reason: format!(
                        "Unsupported ZIP compression method {method} for '{norm_slash}'."
                    ),
                });
            }
            if method == ZIP_METHOD_STORED && compressed_size != uncompressed_size {
                return Err(AddonError::InvalidArchive {
                    reason: format!(
                        "Stored ZIP entry '{norm_slash}' has mismatched compressed and uncompressed sizes."
                    ),
                });
            }
            declared_total = declared_total
                .checked_add(u64::from(uncompressed_size))
                .ok_or_else(|| AddonError::InvalidArchive {
                    reason: "Declared decompressed size overflow.".to_string(),
                })?;
            if declared_total > limits.max_unpacked_bytes {
                return Err(AddonError::InvalidArchive {
                    reason: format!(
                        "ZIP archive unpacked size exceeds limit of {} bytes.",
                        limits.max_unpacked_bytes
                    ),
                });
            }
        }

        entries.push(CentralDirEntry {
            raw_name,
            rel_path,
            norm_slash,
            is_dir: is_dir_hint,
            method,
            crc32,
            compressed_size,
            uncompressed_size,
            local_header_offset,
            #[cfg(unix)]
            is_executable: !is_dir_hint && (unix_mode & 0o100 != 0),
        });
        cursor = next_cursor;
    }

    if cursor != cd_end {
        return Err(AddonError::InvalidArchive {
            reason: "Trailing unparsed bytes inside ZIP central directory.".to_string(),
        });
    }

    let canon_root = fs::canonicalize(dest_dir).map_err(|err| io_err(dest_dir, err))?;
    let mut actual_total: u64 = 0;
    let mut extracted_files = Vec::new();
    #[cfg(unix)]
    let mut executable_files = BTreeSet::new();

    for entry in entries {
        let target = dest_dir.join(&entry.rel_path);
        if entry.is_dir {
            fs::create_dir_all(&target).map_err(|err| io_err(&target, err))?;
            verify_inside_root(&canon_root, &target, &entry.norm_slash)?;
            continue;
        }

        let payload = extract_entry_bytes(
            data,
            cd_start,
            &entry,
            limits.max_unpacked_bytes.saturating_sub(actual_total),
        )?;
        actual_total = actual_total.saturating_add(payload.len() as u64);
        if actual_total > limits.max_unpacked_bytes {
            return Err(AddonError::InvalidArchive {
                reason: format!(
                    "ZIP archive unpacked size exceeds limit of {} bytes.",
                    limits.max_unpacked_bytes
                ),
            });
        }

        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|err| io_err(parent, err))?;
            verify_inside_root(&canon_root, parent, &entry.norm_slash)?;
        }

        let mut out = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&target)
            .map_err(|err| io_err(&target, err))?;
        out.write_all(&payload)
            .map_err(|err| io_err(&target, err))?;
        out.flush().map_err(|err| io_err(&target, err))?;
        drop(out);

        verify_inside_root(&canon_root, &target, &entry.norm_slash)?;
        #[cfg(unix)]
        if entry.is_executable {
            executable_files.insert(entry.norm_slash.clone());
        }
        extracted_files.push(entry.norm_slash);
    }

    extracted_files.sort();
    Ok(UnpackedArchive {
        files: extracted_files,
        #[cfg(unix)]
        executable_files,
    })
}

fn find_eocd(data: &[u8]) -> Result<usize, AddonError> {
    if data.len() < 22 {
        return Err(AddonError::InvalidArchive {
            reason: "Archive is too small to be a valid ZIP file.".to_string(),
        });
    }
    let min_pos = data.len().saturating_sub(22 + usize::from(u16::MAX));
    let mut pos = data.len() - 22;
    loop {
        if read_u32_le(data, pos)? == ZIP_EOCD_SIG {
            let comment_len = usize::from(read_u16_le(data, pos + 20)?);
            if pos + 22 + comment_len == data.len() {
                return Ok(pos);
            }
        }
        if pos == min_pos {
            break;
        }
        pos -= 1;
    }
    Err(AddonError::InvalidArchive {
        reason: "End-of-central-directory signature not found.".to_string(),
    })
}

fn extract_entry_bytes(
    data: &[u8],
    cd_start: usize,
    entry: &CentralDirEntry<'_>,
    remaining_budget: u64,
) -> Result<Vec<u8>, AddonError> {
    let lfh = entry.local_header_offset as usize;
    if lfh + 30 > cd_start {
        return Err(AddonError::InvalidArchive {
            reason: format!(
                "Local file header out of bounds for '{}'.",
                entry.norm_slash
            ),
        });
    }
    if read_u32_le(data, lfh)? != ZIP_LFH_SIG {
        return Err(AddonError::InvalidArchive {
            reason: format!(
                "Invalid local file header signature for '{}'.",
                entry.norm_slash
            ),
        });
    }
    let local_name_len = usize::from(read_u16_le(data, lfh + 26)?);
    let local_extra_len = usize::from(read_u16_le(data, lfh + 28)?);
    let local_name_start = lfh + 30;
    let local_name_end = local_name_start
        .checked_add(local_name_len)
        .ok_or_else(|| AddonError::InvalidArchive {
            reason: "ZIP local filename length overflow.".to_string(),
        })?;
    let data_start =
        local_name_end
            .checked_add(local_extra_len)
            .ok_or_else(|| AddonError::InvalidArchive {
                reason: "ZIP local header extra-field overflow.".to_string(),
            })?;
    let data_end = data_start
        .checked_add(entry.compressed_size as usize)
        .ok_or_else(|| AddonError::InvalidArchive {
            reason: "ZIP compressed payload length overflow.".to_string(),
        })?;
    if data_end > cd_start {
        return Err(AddonError::InvalidArchive {
            reason: format!("Compressed data out of bounds for '{}'.", entry.norm_slash),
        });
    }

    if &data[local_name_start..local_name_end] != entry.raw_name.as_bytes() {
        return Err(AddonError::InvalidArchive {
            reason: format!(
                "ZIP local filename does not match central directory for '{}'.",
                entry.norm_slash
            ),
        });
    }

    let compressed = &data[data_start..data_end];
    let expected_len = u64::from(entry.uncompressed_size);
    if expected_len > remaining_budget {
        return Err(AddonError::InvalidArchive {
            reason: format!(
                "ZIP entry '{}' exceeds remaining unpacked byte budget.",
                entry.norm_slash
            ),
        });
    }

    let out = match entry.method {
        ZIP_METHOD_STORED => compressed.to_vec(),
        ZIP_METHOD_DEFLATE => {
            let cap = remaining_budget.min(expected_len);
            let mut decoder = DeflateDecoder::new(compressed).take(cap.saturating_add(1));
            let mut buf = Vec::with_capacity(usize::try_from(cap).unwrap_or(0));
            decoder
                .read_to_end(&mut buf)
                .map_err(|err| AddonError::InvalidArchive {
                    reason: format!("Failed to inflate ZIP entry '{}': {err}", entry.norm_slash),
                })?;
            if buf.len() as u64 > remaining_budget {
                return Err(AddonError::InvalidArchive {
                    reason: format!(
                        "Decompressed ZIP entry '{}' exceeds unpacked byte limit.",
                        entry.norm_slash
                    ),
                });
            }
            buf
        }
        other => {
            return Err(AddonError::InvalidArchive {
                reason: format!(
                    "Unsupported ZIP compression method {other} for '{}'.",
                    entry.norm_slash
                ),
            });
        }
    };

    if out.len() as u64 != expected_len {
        return Err(AddonError::InvalidArchive {
            reason: format!(
                "ZIP entry '{}' unpacked to {} bytes, expected {expected_len}.",
                entry.norm_slash,
                out.len()
            ),
        });
    }

    let mut crc = Crc::new();
    crc.update(&out);
    if crc.sum() != entry.crc32 {
        return Err(AddonError::InvalidArchive {
            reason: format!(
                "CRC-32 mismatch for ZIP entry '{}': expected {:#010x}, got {:#010x}.",
                entry.norm_slash,
                entry.crc32,
                crc.sum()
            ),
        });
    }

    Ok(out)
}

fn sanitize_zip_entry_path(raw: &str, is_dir: bool) -> Result<(PathBuf, String), AddonError> {
    if raw.is_empty() {
        return Err(AddonError::ZipPathTraversal {
            entry: raw.to_string(),
            reason: "ZIP entry path must not be empty.".to_string(),
        });
    }
    if raw.contains('\0') || raw.chars().any(char::is_control) {
        return Err(AddonError::ZipPathTraversal {
            entry: sanitize_for_error(raw),
            reason: "ZIP entry path contains NUL or control characters.".to_string(),
        });
    }

    let unified = raw.replace('\\', "/");
    if unified.starts_with('/') || Path::new(raw).is_absolute() {
        return Err(AddonError::ZipPathTraversal {
            entry: sanitize_for_error(raw),
            reason: "Absolute paths are forbidden in addon ZIP archives.".to_string(),
        });
    }
    if unified.len() >= 2
        && unified.as_bytes()[0].is_ascii_alphabetic()
        && unified.as_bytes()[1] == b':'
    {
        return Err(AddonError::ZipPathTraversal {
            entry: sanitize_for_error(raw),
            reason: "Drive-prefixed paths are forbidden in addon ZIP archives.".to_string(),
        });
    }

    let trimmed = if is_dir {
        unified.trim_end_matches('/')
    } else {
        unified.as_str()
    };

    let mut segments: Vec<&str> = Vec::new();
    let mut rel = PathBuf::new();
    for seg in trimmed.split('/') {
        if seg.is_empty() {
            return Err(AddonError::ZipPathTraversal {
                entry: sanitize_for_error(raw),
                reason: "Empty path segment in ZIP entry.".to_string(),
            });
        }
        if seg == "." {
            continue;
        }
        if seg == ".." {
            return Err(AddonError::ZipPathTraversal {
                entry: sanitize_for_error(raw),
                reason: "Parent directory traversal ('..') is forbidden in ZIP archives."
                    .to_string(),
            });
        }
        if seg
            .bytes()
            .any(|b| matches!(b, b':' | b'*' | b'?' | b'"' | b'<' | b'>' | b'|'))
        {
            return Err(AddonError::ZipPathTraversal {
                entry: sanitize_for_error(raw),
                reason: format!("Path segment '{seg}' contains disallowed characters."),
            });
        }
        if seg.ends_with(' ') || seg.ends_with('.') || is_windows_reserved_stem(seg) {
            return Err(AddonError::ZipPathTraversal {
                entry: sanitize_for_error(raw),
                reason: format!("Path segment '{seg}' is not portable across operating systems."),
            });
        }
        segments.push(seg);
        rel.push(seg);
    }

    if !is_dir && segments.is_empty() {
        return Err(AddonError::ZipPathTraversal {
            entry: sanitize_for_error(raw),
            reason: "ZIP file entry resolves to an empty path.".to_string(),
        });
    }

    Ok((rel, segments.join("/")))
}

fn verify_inside_root(canon_root: &Path, path: &Path, entry: &str) -> Result<(), AddonError> {
    let meta = fs::symlink_metadata(path).map_err(|err| io_err(path, err))?;
    if meta.file_type().is_symlink() {
        return Err(AddonError::ZipSymlink {
            entry: entry.to_string(),
        });
    }
    let canon = fs::canonicalize(path).map_err(|err| io_err(path, err))?;
    if !canon.starts_with(canon_root) {
        return Err(AddonError::ZipPathTraversal {
            entry: entry.to_string(),
            reason: "Extracted path escapes the temporary unpack directory.".to_string(),
        });
    }
    Ok(())
}

fn read_u16_le(data: &[u8], offset: usize) -> Result<u16, AddonError> {
    let slice = data
        .get(offset..offset + 2)
        .ok_or_else(|| AddonError::InvalidArchive {
            reason: "Unexpected end of ZIP archive.".to_string(),
        })?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32_le(data: &[u8], offset: usize) -> Result<u32, AddonError> {
    let slice = data
        .get(offset..offset + 4)
        .ok_or_else(|| AddonError::InvalidArchive {
            reason: "Unexpected end of ZIP archive.".to_string(),
        })?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

// ---------------------------------------------------------------------------
// Manifest verification and artifact placement
// ---------------------------------------------------------------------------

fn read_and_verify_manifest(
    unpack_dir: &Path,
    entry: &RegistryEntry,
) -> Result<AddonManifest, AddonError> {
    let path = unpack_dir.join("addon.json");
    let meta = fs::symlink_metadata(&path).map_err(|_| AddonError::InvalidBundle {
        slug: entry.slug.clone(),
        reason: "Bundle is missing root addon.json.".to_string(),
    })?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(AddonError::InvalidBundle {
            slug: entry.slug.clone(),
            reason: "Bundle addon.json must be a regular file.".to_string(),
        });
    }
    if meta.len() > MAX_ADDON_JSON_BYTES {
        return Err(AddonError::InvalidBundle {
            slug: entry.slug.clone(),
            reason: format!("Bundle addon.json exceeds {MAX_ADDON_JSON_BYTES} bytes."),
        });
    }
    let raw = fs::read_to_string(&path).map_err(|err| io_err(&path, err))?;
    let manifest: AddonManifest =
        serde_json::from_str(&raw).map_err(|err| AddonError::InvalidBundle {
            slug: entry.slug.clone(),
            reason: format!("Malformed addon.json: {err}"),
        })?;

    validate_slug(&manifest.slug)?;
    if manifest.slug != entry.slug {
        return Err(AddonError::ManifestMismatch {
            field: "slug",
            expected: entry.slug.clone(),
            actual: manifest.slug,
        });
    }
    if manifest.version != entry.version {
        return Err(AddonError::ManifestMismatch {
            field: "version",
            expected: entry.version.clone(),
            actual: manifest.version,
        });
    }
    if let Some(kind) = manifest.kind
        && kind != entry.kind
    {
        return Err(AddonError::ManifestMismatch {
            field: "type",
            expected: entry.kind.as_str().to_string(),
            actual: kind.as_str().to_string(),
        });
    }

    Ok(manifest)
}

enum PlannedPayload {
    CopyFrom {
        src: PathBuf,
        #[cfg(unix)]
        executable: bool,
    },
    InlineBytes(Vec<u8>),
}

struct PlannedFile {
    /// Forward-slash path relative to `config_dir`.
    rel_slash: String,
    rel_path: PathBuf,
    payload: PlannedPayload,
}

impl PlannedFile {
    fn copy_from(
        dst_slash: String,
        unpack_dir: &Path,
        rel: &str,
        preserve_exec: bool,
        unpacked: &UnpackedArchive,
    ) -> Self {
        #[cfg(not(unix))]
        let _ = (preserve_exec, unpacked);
        Self {
            rel_path: path_from_slash(&dst_slash),
            rel_slash: dst_slash,
            payload: PlannedPayload::CopyFrom {
                src: unpack_dir.join(path_from_slash(rel)),
                #[cfg(unix)]
                executable: preserve_exec && unpacked.executable_files.contains(rel),
            },
        }
    }
}

struct InstallPlan {
    artifacts: Vec<InstalledArtifact>,
    files: Vec<PlannedFile>,
    mcp_merge: Option<Map<String, Value>>,
}

fn build_install_plan(
    config_dir: &Path,
    unpack_dir: &Path,
    entry: &RegistryEntry,
    manifest: &AddonManifest,
    unpacked: &UnpackedArchive,
) -> Result<InstallPlan, AddonError> {
    match entry.kind {
        AddonKind::Command => build_command_plan(unpack_dir, entry, unpacked),
        AddonKind::Mcp => build_mcp_plan(config_dir, unpack_dir, entry, manifest, unpacked),
        AddonKind::Tool => build_tool_plan(unpack_dir, entry, unpacked),
    }
}

fn build_command_plan(
    unpack_dir: &Path,
    entry: &RegistryEntry,
    unpacked: &UnpackedArchive,
) -> Result<InstallPlan, AddonError> {
    let slug = &entry.slug;
    let has_command_dir = unpacked.files.iter().any(|f| f == "command/COMMAND.md");
    let nested_cmd_prefix = format!("commands/{slug}/");
    let nested_cmd_md = format!("{nested_cmd_prefix}COMMAND.md");
    let has_nested_cmd = unpacked.files.iter().any(|f| f == &nested_cmd_md);
    let has_root_cmd = unpacked.files.iter().any(|f| f == "COMMAND.md");

    // Reject foreign directories under `commands/`.
    for file in &unpacked.files {
        if let Some(rest) = file.strip_prefix("commands/")
            && let Some((dir_seg, _)) = rest.split_once('/')
            && dir_seg != slug
        {
            return Err(AddonError::InvalidBundle {
                slug: slug.clone(),
                reason: format!(
                    "Command bundle contains unexpected directory 'commands/{dir_seg}/'; expected 'commands/{slug}/'."
                ),
            });
        }
    }

    let cmd_layout_count =
        usize::from(has_command_dir) + usize::from(has_nested_cmd) + usize::from(has_root_cmd);
    if cmd_layout_count == 0 {
        return Err(AddonError::InvalidBundle {
            slug: slug.clone(),
            reason: "Command bundle is missing COMMAND.md.".to_string(),
        });
    }
    if cmd_layout_count > 1 {
        return Err(AddonError::InvalidBundle {
            slug: slug.clone(),
            reason: "Command bundle declares COMMAND.md in multiple conflicting locations."
                .to_string(),
        });
    }

    let mut files = Vec::new();
    let mut artifacts = vec![InstalledArtifact {
        kind: ArtifactKind::Command,
        target: format!("commands/{slug}"),
        mcp_servers: Vec::new(),
    }];

    for rel in &unpacked.files {
        let cmd_sub = if has_command_dir {
            rel.strip_prefix("command/")
        } else if has_nested_cmd {
            rel.strip_prefix(&nested_cmd_prefix)
        } else if rel != "addon.json" && !rel.starts_with("skill/") && !rel.starts_with("skills/") {
            Some(rel.as_str())
        } else {
            None
        };

        if let Some(sub) = cmd_sub {
            files.push(PlannedFile::copy_from(
                format!("commands/{slug}/{sub}"),
                unpack_dir,
                rel,
                false,
                unpacked,
            ));
        }
    }

    // Optional bundled skill installed to `<config>/skills/<slug>/`.
    for file in &unpacked.files {
        if let Some(rest) = file.strip_prefix("skills/")
            && let Some((dir_seg, _)) = rest.split_once('/')
            && dir_seg != slug
        {
            return Err(AddonError::InvalidBundle {
                slug: slug.clone(),
                reason: format!(
                    "Command bundle contains unexpected skill directory 'skills/{dir_seg}/'; expected 'skills/{slug}/'."
                ),
            });
        }
    }

    let has_skill_dir = unpacked.files.iter().any(|f| f.starts_with("skill/"));
    let nested_skill_prefix = format!("skills/{slug}/");
    let has_nested_skill = unpacked
        .files
        .iter()
        .any(|f| f.starts_with(&nested_skill_prefix));

    if has_skill_dir && has_nested_skill {
        return Err(AddonError::InvalidBundle {
            slug: slug.clone(),
            reason: "Command bundle contains both 'skill/' and 'skills/<slug>/' directories."
                .to_string(),
        });
    }

    if has_skill_dir || has_nested_skill {
        if slug == SERVER_SKILL_NAME {
            return Err(AddonError::InvalidBundle {
                slug: slug.clone(),
                reason: format!(
                    "Refusing to install a skill using reserved server skill name '{SERVER_SKILL_NAME}'."
                ),
            });
        }
        let skill_prefix = if has_skill_dir {
            "skill/"
        } else {
            nested_skill_prefix.as_str()
        };
        let expected_skill_md = format!("{skill_prefix}SKILL.md");
        if !unpacked.files.iter().any(|f| f == &expected_skill_md) {
            return Err(AddonError::InvalidBundle {
                slug: slug.clone(),
                reason: format!("Bundled skill directory '{skill_prefix}' is missing SKILL.md."),
            });
        }
        artifacts.push(InstalledArtifact {
            kind: ArtifactKind::Skill,
            target: format!("skills/{slug}"),
            mcp_servers: Vec::new(),
        });
        for rel in &unpacked.files {
            if let Some(sub) = rel.strip_prefix(skill_prefix) {
                files.push(PlannedFile::copy_from(
                    format!("skills/{slug}/{sub}"),
                    unpack_dir,
                    rel,
                    false,
                    unpacked,
                ));
            }
        }
    }

    files.sort_by(|a, b| a.rel_slash.cmp(&b.rel_slash));
    Ok(InstallPlan {
        artifacts,
        files,
        mcp_merge: None,
    })
}

fn build_mcp_plan(
    config_dir: &Path,
    unpack_dir: &Path,
    entry: &RegistryEntry,
    manifest: &AddonManifest,
    unpacked: &UnpackedArchive,
) -> Result<InstallPlan, AddonError> {
    let slug = &entry.slug;
    let has_mcp_file = unpacked.files.iter().any(|f| f == "mcp.json");

    let servers_map = match (has_mcp_file, &manifest.mcp_servers) {
        (true, Some(_)) => {
            return Err(AddonError::InvalidBundle {
                slug: slug.clone(),
                reason: "MCP bundle defines both 'mcp.json' and inline 'mcpServers' in addon.json."
                    .to_string(),
            });
        }
        (false, None) => {
            return Err(AddonError::InvalidBundle {
                slug: slug.clone(),
                reason: "MCP bundle must provide 'mcp.json' or inline 'mcpServers' in addon.json."
                    .to_string(),
            });
        }
        (true, None) => {
            let mcp_path = unpack_dir.join("mcp.json");
            let raw = fs::read_to_string(&mcp_path).map_err(|err| io_err(&mcp_path, err))?;
            let val: Value =
                serde_json::from_str(&raw).map_err(|err| AddonError::InvalidBundle {
                    slug: slug.clone(),
                    reason: format!("Malformed mcp.json in bundle: {err}"),
                })?;
            val.as_object()
                .and_then(|obj| obj.get("mcpServers"))
                .and_then(Value::as_object)
                .cloned()
                .ok_or_else(|| AddonError::InvalidBundle {
                    slug: slug.clone(),
                    reason: "Bundle mcp.json must contain a top-level 'mcpServers' object."
                        .to_string(),
                })?
        }
        (false, Some(inline)) => inline.clone(),
    };

    if servers_map.is_empty() {
        return Err(AddonError::InvalidBundle {
            slug: slug.clone(),
            reason: "MCP bundle 'mcpServers' fragment must define at least one server.".to_string(),
        });
    }

    let mut server_keys = Vec::with_capacity(servers_map.len());
    for (key, value) in &servers_map {
        validate_mcp_server_entry(slug, key, value)?;
        server_keys.push(key.clone());
    }
    server_keys.sort();

    // Refuse overwriting an existing key in `<config>/mcp.json`.
    let existing_mcp = read_mcp_config_object(config_dir)?;
    if let Some(existing_servers) = existing_mcp.get("mcpServers").and_then(Value::as_object) {
        for key in &server_keys {
            if existing_servers.contains_key(key) {
                return Err(AddonError::DestinationConflict {
                    path: format!("mcp.json#mcpServers.{key}"),
                });
            }
        }
    }

    let mut files = Vec::new();
    for rel in &unpacked.files {
        files.push(PlannedFile::copy_from(
            format!("addons/{slug}/{rel}"),
            unpack_dir,
            rel,
            true,
            unpacked,
        ));
    }
    if !has_mcp_file {
        let mut fragment = Map::new();
        fragment.insert("mcpServers".to_string(), Value::Object(servers_map.clone()));
        let serialized = serde_json::to_string_pretty(&Value::Object(fragment)).map_err(|err| {
            AddonError::InvalidBundle {
                slug: slug.clone(),
                reason: format!("Failed to serialize mcpServers fragment: {err}"),
            }
        })?;
        let dst_slash = format!("addons/{slug}/mcp.json");
        files.push(PlannedFile {
            rel_path: path_from_slash(&dst_slash),
            rel_slash: dst_slash,
            payload: PlannedPayload::InlineBytes(format!("{serialized}\n").into_bytes()),
        });
    }

    files.sort_by(|a, b| a.rel_slash.cmp(&b.rel_slash));
    Ok(InstallPlan {
        artifacts: vec![InstalledArtifact {
            kind: ArtifactKind::Mcp,
            target: "mcp.json".to_string(),
            mcp_servers: server_keys,
        }],
        files,
        mcp_merge: Some(servers_map),
    })
}

fn validate_mcp_server_entry(slug: &str, key: &str, value: &Value) -> Result<(), AddonError> {
    if key.is_empty()
        || key.len() > MAX_SLUG_LEN
        || key.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(AddonError::InvalidBundle {
            slug: slug.to_string(),
            reason: format!("Invalid MCP server name '{}'.", sanitize_for_error(key)),
        });
    }
    if RESERVED_MCP_SERVER_KEYS
        .iter()
        .any(|reserved| key.eq_ignore_ascii_case(reserved))
    {
        return Err(AddonError::InvalidBundle {
            slug: slug.to_string(),
            reason: format!("MCP addon cannot redefine reserved server '{key}'."),
        });
    }
    let Some(obj) = value.as_object() else {
        return Err(AddonError::InvalidBundle {
            slug: slug.to_string(),
            reason: format!("MCP server entry '{key}' must be a JSON object."),
        });
    };
    if let Some(cmd) = obj.get("command") {
        let Some(cmd_str) = cmd.as_str() else {
            return Err(AddonError::InvalidBundle {
                slug: slug.to_string(),
                reason: format!("MCP server '{key}' field 'command' must be a string."),
            });
        };
        if cmd_str.trim().is_empty() || cmd_str.chars().any(char::is_control) {
            return Err(AddonError::InvalidBundle {
                slug: slug.to_string(),
                reason: format!("MCP server '{key}' has an empty or control-character command."),
            });
        }
    }
    Ok(())
}

fn build_tool_plan(
    unpack_dir: &Path,
    entry: &RegistryEntry,
    unpacked: &UnpackedArchive,
) -> Result<InstallPlan, AddonError> {
    let slug = &entry.slug;
    let has_payload = unpacked.files.iter().any(|f| f != "addon.json");
    if !has_payload {
        return Err(AddonError::InvalidBundle {
            slug: slug.clone(),
            reason: "Tool bundle contains no payload files besides addon.json.".to_string(),
        });
    }

    let mut files = Vec::with_capacity(unpacked.files.len());
    for rel in &unpacked.files {
        files.push(PlannedFile::copy_from(
            format!("addons/{slug}/{rel}"),
            unpack_dir,
            rel,
            true,
            unpacked,
        ));
    }

    files.sort_by(|a, b| a.rel_slash.cmp(&b.rel_slash));
    Ok(InstallPlan {
        artifacts: vec![InstalledArtifact {
            kind: ArtifactKind::Tool,
            target: format!("addons/{slug}"),
            mcp_servers: Vec::new(),
        }],
        files,
        mcp_merge: None,
    })
}

fn verify_plan_destinations_free(config_dir: &Path, plan: &InstallPlan) -> Result<(), AddonError> {
    for planned in &plan.files {
        let dst = config_dir.join(&planned.rel_path);
        if dst.exists() || fs::symlink_metadata(&dst).is_ok() {
            return Err(AddonError::DestinationConflict {
                path: planned.rel_slash.clone(),
            });
        }
    }
    Ok(())
}

struct CommittedInstall {
    artifacts: Vec<InstalledArtifact>,
    files: Vec<String>,
    file_digests: Vec<FileDigest>,
}

fn execute_install_plan(
    config_dir: &Path,
    plan: &InstallPlan,
    rollback: &mut InstallRollback,
) -> Result<CommittedInstall, AddonError> {
    let mut files = Vec::with_capacity(plan.files.len());
    let mut digests = Vec::with_capacity(plan.files.len());

    for planned in &plan.files {
        let dst = config_dir.join(&planned.rel_path);
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).map_err(|err| io_err(parent, err))?;
        }
        let bytes = match &planned.payload {
            PlannedPayload::CopyFrom { src, .. } => {
                fs::read(src).map_err(|err| io_err(src, err))?
            }
            PlannedPayload::InlineBytes(data) => data.clone(),
        };

        let mut out = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&dst)
            .map_err(|err| io_err(&dst, err))?;
        out.write_all(&bytes).map_err(|err| io_err(&dst, err))?;
        out.flush().map_err(|err| io_err(&dst, err))?;
        drop(out);

        #[cfg(unix)]
        if let PlannedPayload::CopyFrom {
            executable: true, ..
        } = planned.payload
        {
            use std::os::unix::fs::PermissionsExt as _;
            let perms = fs::Permissions::from_mode(0o755);
            fs::set_permissions(&dst, perms).map_err(|err| io_err(&dst, err))?;
        }

        let stop_dir = planned
            .rel_slash
            .split('/')
            .next()
            .map(|root| config_dir.join(root))
            .unwrap_or_else(|| config_dir.to_path_buf());
        rollback.written_files.push((dst, stop_dir));

        let digest = sha256_hex(&bytes);
        let size = bytes.len() as u64;
        files.push(planned.rel_slash.clone());
        digests.push(FileDigest {
            path: planned.rel_slash.clone(),
            sha256: digest,
            size,
        });
    }

    if let Some(ref fragment) = plan.mcp_merge {
        let mcp_path = user_mcp_config_file(config_dir);
        let prior = if mcp_path.is_file() {
            Some(fs::read(&mcp_path).map_err(|err| io_err(&mcp_path, err))?)
        } else {
            None
        };
        rollback.prior_mcp_json = Some((mcp_path.clone(), prior));

        let mut obj = read_mcp_config_object(config_dir)?;
        let entry = obj
            .entry("mcpServers".to_string())
            .or_insert_with(|| Value::Object(Map::new()));
        let servers = entry
            .as_object_mut()
            .ok_or_else(|| AddonError::InvalidLedger {
                path: mcp_path.display().to_string(),
                reason: "Existing mcp.json field 'mcpServers' is not an object.".to_string(),
            })?;
        for (key, value) in fragment {
            servers.insert(key.clone(), value.clone());
        }
        write_json_atomic(&mcp_path, &Value::Object(obj))?;
    }

    Ok(CommittedInstall {
        artifacts: plan.artifacts.clone(),
        files,
        file_digests: digests,
    })
}

fn read_mcp_config_object(config_dir: &Path) -> Result<Map<String, Value>, AddonError> {
    let mcp_path = user_mcp_config_file(config_dir);
    if !mcp_path.is_file() {
        return Ok(Map::new());
    }
    let raw = fs::read_to_string(&mcp_path).map_err(|err| io_err(&mcp_path, err))?;
    let val: Value = serde_json::from_str(&raw).map_err(|err| AddonError::InvalidLedger {
        path: mcp_path.display().to_string(),
        reason: format!("Malformed mcp.json: {err}"),
    })?;
    val.as_object()
        .cloned()
        .ok_or_else(|| AddonError::InvalidLedger {
            path: mcp_path.display().to_string(),
            reason: "Top-level mcp.json value must be an object.".to_string(),
        })
}

fn remove_mcp_servers_from_config(config_dir: &Path, keys: &[String]) -> Result<(), AddonError> {
    let mcp_path = user_mcp_config_file(config_dir);
    if !mcp_path.is_file() {
        return Ok(());
    }
    let mut obj = read_mcp_config_object(config_dir)?;
    if let Some(servers) = obj.get_mut("mcpServers").and_then(Value::as_object_mut) {
        for key in keys {
            servers.remove(key);
        }
        if servers.is_empty() && obj.len() == 1 {
            match fs::remove_file(&mcp_path) {
                Ok(()) => return Ok(()),
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(()),
                Err(err) => return Err(io_err(&mcp_path, err)),
            }
        }
    }
    write_json_atomic(&mcp_path, &Value::Object(obj))
}

fn validate_ledger_file_path<'a>(
    rel: &'a str,
    slug: &str,
    ledger_path: &Path,
) -> Result<(&'a str, PathBuf), AddonError> {
    if rel.is_empty() || rel.contains('\0') || rel.contains('\\') || rel.starts_with('/') {
        return Err(AddonError::InvalidLedger {
            path: ledger_path.display().to_string(),
            reason: format!("Unsafe relative path '{rel}' in ledger."),
        });
    }
    let segments: Vec<&str> = rel.split('/').collect();
    if segments.len() < 3 {
        return Err(AddonError::InvalidLedger {
            path: ledger_path.display().to_string(),
            reason: format!("Ledger path '{rel}' is outside addon payload root."),
        });
    }
    let root = segments[0];
    if !matches!(root, "commands" | "skills" | "addons") {
        return Err(AddonError::InvalidLedger {
            path: ledger_path.display().to_string(),
            reason: format!("Ledger path '{rel}' targets disallowed root '{root}'."),
        });
    }
    if segments[1] != slug {
        return Err(AddonError::InvalidLedger {
            path: ledger_path.display().to_string(),
            reason: format!("Ledger path '{rel}' does not belong to addon '{slug}'."),
        });
    }
    let mut path = PathBuf::new();
    for seg in &segments {
        if seg.is_empty() || *seg == "." || *seg == ".." {
            return Err(AddonError::InvalidLedger {
                path: ledger_path.display().to_string(),
                reason: format!("Ledger path '{rel}' contains invalid segment '{seg}'."),
            });
        }
        path.push(seg);
    }
    if path
        .components()
        .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err(AddonError::InvalidLedger {
            path: ledger_path.display().to_string(),
            reason: format!("Ledger path '{rel}' contains non-normal path components."),
        });
    }
    Ok((root, path))
}

fn path_from_slash(slash: &str) -> PathBuf {
    let mut out = PathBuf::new();
    for seg in slash.split('/') {
        if !seg.is_empty() {
            out.push(seg);
        }
    }
    out
}

fn prune_empty_ancestors(start: Option<&Path>, stop_at: &Path) {
    let mut current = start;
    while let Some(dir) = current {
        if dir == stop_at || !dir.starts_with(stop_at) {
            break;
        }
        if fs::remove_dir(dir).is_err() {
            break;
        }
        current = dir.parent();
    }
}

fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), AddonError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| io_err(parent, err))?;
    }
    let text = serde_json::to_string_pretty(value).map_err(|err| AddonError::Io {
        path: path.display().to_string(),
        reason: err.to_string(),
    })?;
    let file_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("addon");
    let tmp_path = path.with_file_name(format!(".{file_name}.{}.tmp", uuid::Uuid::new_v4()));
    let mut tmp_guard = TempFileGuard::new(tmp_path.clone());

    let mut tmp = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp_path)
        .map_err(|err| io_err(&tmp_path, err))?;
    tmp.write_all(format!("{text}\n").as_bytes())
        .map_err(|err| io_err(&tmp_path, err))?;
    tmp.flush().map_err(|err| io_err(&tmp_path, err))?;
    drop(tmp);

    fs::rename(&tmp_path, path).map_err(|err| io_err(path, err))?;
    tmp_guard.disarm();
    Ok(())
}

fn io_err(path: &Path, err: std::io::Error) -> AddonError {
    AddonError::Io {
        path: path.display().to_string(),
        reason: err.to_string(),
    }
}

/// Formats the current system wall-clock time as an RFC 3339 UTC timestamp (`YYYY-MM-DDTHH:MM:SSZ`).
fn format_utc_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format_unix_seconds_utc(secs)
}

fn format_unix_seconds_utc(total_secs: u64) -> String {
    let days = (total_secs / 86_400) as i64;
    let rem = total_secs % 86_400;
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;
    let second = rem % 60;

    // Howard Hinnant civil-from-days algorithm (proleptic Gregorian calendar).
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(month <= 2);

    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

// ---------------------------------------------------------------------------
// RAII cleanup guards
// ---------------------------------------------------------------------------

struct TempFileGuard {
    path: PathBuf,
    armed: bool,
}

impl TempFileGuard {
    fn new(path: PathBuf) -> Self {
        Self { path, armed: true }
    }

    fn remove_now(&mut self) {
        if self.armed {
            let _ = fs::remove_file(&self.path);
            self.armed = false;
        }
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        self.remove_now();
    }
}

struct TempDirGuard {
    path: PathBuf,
}

impl TempDirGuard {
    fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

struct EmptyDirCleanup(PathBuf);

impl Drop for EmptyDirCleanup {
    fn drop(&mut self) {
        let _ = fs::remove_dir(&self.0);
    }
}

#[derive(Default)]
struct InstallRollback {
    written_files: Vec<(PathBuf, PathBuf)>,
    prior_mcp_json: Option<(PathBuf, Option<Vec<u8>>)>,
    disarmed: bool,
}

impl InstallRollback {
    fn disarm(&mut self) {
        self.disarmed = true;
    }
}

impl Drop for InstallRollback {
    fn drop(&mut self) {
        if self.disarmed {
            return;
        }
        for (path, stop_dir) in self.written_files.iter().rev() {
            let _ = fs::remove_file(path);
            prune_empty_ancestors(path.parent(), stop_dir);
        }
        if let Some((ref mcp_path, ref prior)) = self.prior_mcp_json {
            match prior {
                Some(bytes) => {
                    let _ = fs::write(mcp_path, bytes);
                }
                None => {
                    let _ = fs::remove_file(mcp_path);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "test/addons/test.rs"]
mod tests;
