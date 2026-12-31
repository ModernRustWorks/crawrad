//! Pure model and persistence for the Data Explorer's "Connect to a database" dialog.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Supported database engines in the Connect dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConnectKind {
    #[default]
    Sqlite,
    Postgres,
    MySql,
    SqlServer,
    Firebird,
}

impl ConnectKind {
    /// Human-readable label shown on the segmented kind selector.
    pub fn label(self) -> &'static str {
        match self {
            Self::Sqlite => "SQLite",
            Self::Postgres => "PostgreSQL",
            Self::MySql => "MySQL",
            Self::SqlServer => "SQL Server",
            Self::Firebird => "Firebird",
        }
    }

    /// Default TCP port for network databases, or `None` for SQLite.
    pub fn default_port(self) -> Option<u16> {
        match self {
            Self::Sqlite => None,
            Self::Postgres => Some(5432),
            Self::MySql => Some(3306),
            Self::SqlServer => Some(1433),
            Self::Firebird => Some(3050),
        }
    }

    /// URL scheme recognized by `crawrad-dbprobe`.
    pub fn scheme(self) -> &'static str {
        match self {
            Self::Sqlite => "sqlite",
            Self::Postgres => "postgres",
            Self::MySql => "mysql",
            Self::SqlServer => "mssql",
            Self::Firebird => "firebird",
        }
    }

    /// Parses a kind name such as `"sqlite"`, `"postgres"`, `"mysql"`, `"sqlserver"` or
    /// `"firebird"`.
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "sqlite" => Ok(Self::Sqlite),
            "postgres" | "postgresql" => Ok(Self::Postgres),
            "mysql" | "mariadb" => Ok(Self::MySql),
            "sqlserver" | "mssql" => Ok(Self::SqlServer),
            "firebird" => Ok(Self::Firebird),
            other => Err(format!(
                "Unknown connection kind '{other}'. Expected sqlite, postgres, mysql, sqlserver or firebird."
            )),
        }
    }
}

/// Editable fields of the Connect dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectForm {
    pub kind: ConnectKind,
    pub name: String,
    pub file: String,
    pub host: String,
    pub port: String,
    pub database: String,
    pub user: String,
    pub password: String,
    pub remember: bool,
}

impl Default for ConnectForm {
    fn default() -> Self {
        Self {
            kind: ConnectKind::Sqlite,
            name: String::new(),
            file: String::new(),
            host: "localhost".to_string(),
            port: String::new(),
            database: String::new(),
            user: String::new(),
            password: String::new(),
            remember: false,
        }
    }
}

impl ConnectForm {
    /// Switches the database kind, updating `port` only when it is empty or
    /// still matches the previous kind's default port.
    pub fn set_kind(&mut self, kind: ConnectKind) {
        let prev_default = self
            .kind
            .default_port()
            .map(|p| p.to_string())
            .unwrap_or_default();
        let trimmed = self.port.trim();
        if trimmed.is_empty() || trimmed == prev_default {
            self.port = kind
                .default_port()
                .map(|p| p.to_string())
                .unwrap_or_default();
        }
        self.kind = kind;
    }

    /// Builds the display/storage URL WITHOUT the password.
    pub fn url(&self) -> String {
        self.build_url(false)
    }

    /// Builds the dial URL WITH the password for `crawrad-dbprobe`; never shown, saved, or logged.
    pub fn dial_url(&self) -> String {
        self.build_url(true)
    }

    /// Explanatory note shown beside the URL preview.
    pub fn note(&self) -> &'static str {
        match self.kind {
            ConnectKind::Sqlite => "Saved in the project.",
            ConnectKind::Firebird => {
                "Saved without the password. Database: an alias or a path on the server."
            }
            _ => "Saved in the project without the password.",
        }
    }

    /// Validates the form against required fields and existing connection names.
    pub fn check(&self, existing_names: &[String]) -> Result<(), String> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err("Name is required.".to_string());
        }
        if existing_names
            .iter()
            .any(|n| n.trim().eq_ignore_ascii_case(name))
        {
            return Err(format!("A connection named \"{name}\" already exists."));
        }
        if self.kind == ConnectKind::Sqlite {
            if self.file.trim().is_empty() {
                return Err("File is required.".to_string());
            }
            return Ok(());
        }
        if self.host.trim().is_empty() {
            return Err("Host is required.".to_string());
        }
        let port_ok = self.port.trim().parse::<u16>().is_ok_and(|p| p >= 1);
        if !port_ok {
            return Err("Port must be a number from 1 to 65535.".to_string());
        }
        if self.database.trim().is_empty() {
            return Err("Database is required.".to_string());
        }
        Ok(())
    }

    fn build_url(&self, include_password: bool) -> String {
        if self.kind == ConnectKind::Sqlite {
            return format!("sqlite://{}", self.file.trim());
        }
        let scheme = self.kind.scheme();
        let user = percent_encode(self.user.trim());
        let host = self.host.trim();
        let port = self.port.trim();
        let mut database = self.database.trim();
        if self.kind == ConnectKind::Firebird {
            // The path of a file in Linux has a `/` of its own.
            database = database.trim_start_matches('/');
        }
        let port_part = if port.is_empty() {
            String::new()
        } else {
            format!(":{port}")
        };
        let auth = if include_password && !self.password.is_empty() {
            let pass = percent_encode(&self.password);
            format!("{user}:{pass}@")
        } else if !user.is_empty() {
            format!("{user}@")
        } else {
            String::new()
        };
        format!("{scheme}://{auth}{host}{port_part}/{database}")
    }
}

/// Percent-encodes characters outside RFC 3986 unreserved (`A-Z`, `a-z`, `0-9`, `-`, `_`, `.`, `~`).
pub fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(*byte as char);
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// Strips any password from `user:password@` in a URL, leaving `user@`.
pub fn strip_url_password(raw: &str) -> String {
    let Some((scheme, rest)) = raw.split_once("://") else {
        return raw.to_string();
    };
    if scheme.eq_ignore_ascii_case("sqlite") {
        return raw.to_string();
    }
    let (authority, path_part) = match rest.split_once('/') {
        Some((a, p)) => (a, Some(p)),
        None => (rest, None),
    };
    let Some((userinfo, host)) = authority.rsplit_once('@') else {
        return raw.to_string();
    };
    let clean_auth = match userinfo.split_once(':') {
        Some(("", _)) => host.to_string(),
        Some((user, _)) => format!("{user}@{host}"),
        None => authority.to_string(),
    };
    match path_part {
        Some(p) => format!("{scheme}://{clean_auth}/{p}"),
        None => format!("{scheme}://{clean_auth}"),
    }
}

/// Injects a percent-encoded `password` into a plain URL for probing.
pub fn with_url_password(plain_url: &str, password: &str) -> String {
    if password.is_empty() {
        return plain_url.to_string();
    }
    let Some((scheme, rest)) = plain_url.split_once("://") else {
        return plain_url.to_string();
    };
    if scheme.eq_ignore_ascii_case("sqlite") {
        return plain_url.to_string();
    }
    let (authority, path_part) = match rest.split_once('/') {
        Some((a, p)) => (a, Some(p)),
        None => (rest, None),
    };
    let enc_pass = percent_encode(password);
    let auth = match authority.rsplit_once('@') {
        Some((userinfo, host)) => {
            let user = userinfo.split_once(':').map_or(userinfo, |(u, _)| u);
            format!("{user}:{enc_pass}@{host}")
        }
        None => format!(":{enc_pass}@{authority}"),
    };
    match path_part {
        Some(p) => format!("{scheme}://{auth}/{p}"),
        None => format!("{scheme}://{auth}"),
    }
}

/// A database connection saved in `<project>/.crawrad/connections.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedConnection {
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub remember: bool,
}

fn connections_file(project_dir: &Path) -> PathBuf {
    project_dir.join(".crawrad").join("connections.json")
}

/// Loads saved connections from `<project>/.crawrad/connections.json`.
///
/// Returns an empty list if the file is missing or cannot be parsed.
pub fn load_saved(project_dir: &Path) -> Vec<SavedConnection> {
    let path = connections_file(project_dir);
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str(&text).unwrap_or_default()
}

/// Saves `list` pretty-printed to `<project>/.crawrad/connections.json`,
/// stripping any password from every URL before writing.
pub fn save_saved(project_dir: &Path, list: &[SavedConnection]) -> Result<(), String> {
    let path = connections_file(project_dir);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let sanitized: Vec<SavedConnection> = list
        .iter()
        .map(|c| SavedConnection {
            name: c.name.clone(),
            url: strip_url_password(&c.url),
            remember: c.remember,
        })
        .collect();
    let json = serde_json::to_string_pretty(&sanitized).map_err(|e| e.to_string())?;
    crawrad_os::safe_file::write(path, json).map_err(|e| e.to_string())
}
