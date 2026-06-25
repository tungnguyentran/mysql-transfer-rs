//! Configuration: typed structs, YAML loading, validation, CLI overrides.

use crate::error::{Result, TransferError};
use serde::Deserialize;
use std::path::Path;

fn default_true() -> bool { true }
fn default_ssh_port() -> u16 { 22 }

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SshConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub host: String,
    #[serde(default = "default_ssh_port")]
    pub port: u16,
    #[serde(default)]
    pub user: String,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub key_file: Option<String>,
    #[serde(default)]
    pub key_password: Option<String>,
}

impl Default for SshConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            host: String::new(),
            port: 22,
            user: String::new(),
            password: None,
            key_file: None,
            key_password: None,
        }
    }
}

impl SshConfig {
    pub fn validate(&self, label: &str) -> Vec<String> {
        let mut errs = Vec::new();
        if self.enabled {
            if self.host.is_empty() {
                errs.push(format!("{label} SSH: host is required"));
            }
            if self.user.is_empty() {
                errs.push(format!("{label} SSH: user is required"));
            }
            if self.password.is_none() && self.key_file.is_none() {
                errs.push(format!("{label} SSH: password or key_file is required"));
            }
        }
        errs
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct ConnectionConfig {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub database: String,
    pub charset: String,
    pub ssh: SshConfig,
}

impl Default for ConnectionConfig {
    fn default() -> Self {
        Self {
            host: "localhost".into(),
            port: 3306,
            user: "root".into(),
            password: String::new(),
            database: String::new(),
            charset: "utf8mb4".into(),
            ssh: SshConfig::default(),
        }
    }
}

impl ConnectionConfig {
    pub fn validate(&self, label: &str) -> Vec<String> {
        let mut errs = Vec::new();
        if self.host.is_empty() {
            errs.push(format!("{label}: host is required"));
        }
        if self.database.is_empty() {
            errs.push(format!("{label}: database is required"));
        }
        if self.user.is_empty() {
            errs.push(format!("{label}: user is required"));
        }
        errs.extend(self.ssh.validate(label));
        errs
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TransferConfig {
    pub source: ConnectionConfig,
    pub dest: ConnectionConfig,
    pub tables: Vec<String>,
    pub exclude_tables: Vec<String>,
    pub chunk_size: usize,
    pub workers: usize,
    pub drop_existing: bool,
    pub truncate: bool,
    pub incremental: bool,
    pub incremental_column: String,
    pub include_views: bool,
    pub include_routines: bool,
    pub include_triggers: bool,
    pub dry_run: bool,
}

impl Default for TransferConfig {
    fn default() -> Self {
        Self {
            source: ConnectionConfig::default(),
            dest: ConnectionConfig::default(),
            tables: Vec::new(),
            exclude_tables: Vec::new(),
            chunk_size: 10_000,
            workers: 4,
            drop_existing: false,
            truncate: false,
            incremental: false,
            incremental_column: String::new(),
            include_views: false,
            include_routines: false,
            include_triggers: false,
            dry_run: false,
        }
    }
}

impl TransferConfig {
    pub fn validate(&self) -> Vec<String> {
        let mut errs = Vec::new();
        errs.extend(self.source.validate("source"));
        errs.extend(self.dest.validate("dest"));
        if self.incremental && self.incremental_column.is_empty() {
            errs.push("--incremental-column is required when --incremental is set".into());
        }
        if self.chunk_size < 1 {
            errs.push("--chunk-size must be >= 1".into());
        }
        if self.workers < 1 {
            errs.push("--workers must be >= 1".into());
        }
        errs
    }
}

// --- YAML loading -----------------------------------------------------------

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawOptions {
    tables: Vec<String>,
    exclude_tables: Vec<String>,
    chunk_size: Option<usize>,
    workers: Option<usize>,
    drop_existing: bool,
    truncate: bool,
    incremental: bool,
    incremental_column: String,
    include_views: bool,
    include_routines: bool,
    include_triggers: bool,
    dry_run: bool,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RawConfig {
    source: ConnectionConfig,
    dest: Option<ConnectionConfig>,
    destination: Option<ConnectionConfig>,
    options: RawOptions,
}

pub fn load_config(path: Option<&Path>) -> Result<TransferConfig> {
    let Some(path) = path else {
        return Ok(TransferConfig::default());
    };
    if !path.exists() {
        return Err(TransferError::Config(format!(
            "Config file not found: {}",
            path.display()
        )));
    }
    let text = std::fs::read_to_string(path)?;
    let raw: RawConfig =
        serde_yaml::from_str(&text).map_err(|e| TransferError::Config(e.to_string()))?;

    let defaults = TransferConfig::default();
    let o = raw.options;
    Ok(TransferConfig {
        source: raw.source,
        dest: raw.dest.or(raw.destination).unwrap_or_default(),
        tables: o.tables,
        exclude_tables: o.exclude_tables,
        chunk_size: o.chunk_size.unwrap_or(defaults.chunk_size),
        workers: o.workers.unwrap_or(defaults.workers),
        drop_existing: o.drop_existing,
        truncate: o.truncate,
        incremental: o.incremental,
        incremental_column: o.incremental_column,
        include_views: o.include_views,
        include_routines: o.include_routines,
        include_triggers: o.include_triggers,
        dry_run: o.dry_run,
    })
}

// --- CLI overrides ----------------------------------------------------------

#[derive(Debug, Default)]
pub struct CliOverrides {
    pub source_host: Option<String>,
    pub source_port: Option<u16>,
    pub source_user: Option<String>,
    pub source_password: Option<String>,
    pub source_db: Option<String>,
    pub source_ssh_host: Option<String>,
    pub source_ssh_port: Option<u16>,
    pub source_ssh_user: Option<String>,
    pub source_ssh_password: Option<String>,
    pub source_ssh_key: Option<String>,
    pub dest_host: Option<String>,
    pub dest_port: Option<u16>,
    pub dest_user: Option<String>,
    pub dest_password: Option<String>,
    pub dest_db: Option<String>,
    pub dest_ssh_host: Option<String>,
    pub dest_ssh_port: Option<u16>,
    pub dest_ssh_user: Option<String>,
    pub dest_ssh_password: Option<String>,
    pub dest_ssh_key: Option<String>,
    pub tables: Option<String>,
    pub exclude_tables: Option<String>,
    pub chunk_size: Option<usize>,
    pub workers: Option<usize>,
    pub drop_existing: Option<bool>,
    pub truncate: Option<bool>,
    pub incremental: Option<bool>,
    pub incremental_column: Option<String>,
    pub include_views: Option<bool>,
    pub include_routines: Option<bool>,
    pub include_triggers: Option<bool>,
    pub dry_run: Option<bool>,
}

fn split_csv(s: &str) -> Vec<String> {
    s.split(',')
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect()
}

pub fn apply_cli_overrides(cfg: &mut TransferConfig, ov: &CliOverrides) {
    // Direct connection fields.
    if let Some(v) = &ov.source_host { cfg.source.host = v.clone(); }
    if let Some(v) = ov.source_port { cfg.source.port = v; }
    if let Some(v) = &ov.source_user { cfg.source.user = v.clone(); }
    if let Some(v) = &ov.source_password { cfg.source.password = v.clone(); }
    if let Some(v) = &ov.source_db { cfg.source.database = v.clone(); }
    if let Some(v) = &ov.dest_host { cfg.dest.host = v.clone(); }
    if let Some(v) = ov.dest_port { cfg.dest.port = v; }
    if let Some(v) = &ov.dest_user { cfg.dest.user = v.clone(); }
    if let Some(v) = &ov.dest_password { cfg.dest.password = v.clone(); }
    if let Some(v) = &ov.dest_db { cfg.dest.database = v.clone(); }

    // SSH fields — any SSH override enables SSH (Python parity).
    if let Some(v) = &ov.source_ssh_host { cfg.source.ssh.enabled = true; cfg.source.ssh.host = v.clone(); }
    if let Some(v) = ov.source_ssh_port { cfg.source.ssh.enabled = true; cfg.source.ssh.port = v; }
    if let Some(v) = &ov.source_ssh_user { cfg.source.ssh.enabled = true; cfg.source.ssh.user = v.clone(); }
    if let Some(v) = &ov.source_ssh_password { cfg.source.ssh.enabled = true; cfg.source.ssh.password = Some(v.clone()); }
    if let Some(v) = &ov.source_ssh_key { cfg.source.ssh.enabled = true; cfg.source.ssh.key_file = Some(v.clone()); }
    if let Some(v) = &ov.dest_ssh_host { cfg.dest.ssh.enabled = true; cfg.dest.ssh.host = v.clone(); }
    if let Some(v) = ov.dest_ssh_port { cfg.dest.ssh.enabled = true; cfg.dest.ssh.port = v; }
    if let Some(v) = &ov.dest_ssh_user { cfg.dest.ssh.enabled = true; cfg.dest.ssh.user = v.clone(); }
    if let Some(v) = &ov.dest_ssh_password { cfg.dest.ssh.enabled = true; cfg.dest.ssh.password = Some(v.clone()); }
    if let Some(v) = &ov.dest_ssh_key { cfg.dest.ssh.enabled = true; cfg.dest.ssh.key_file = Some(v.clone()); }

    // Scalars.
    if let Some(v) = ov.chunk_size { cfg.chunk_size = v; }
    if let Some(v) = ov.workers { cfg.workers = v; }
    if let Some(v) = ov.drop_existing { cfg.drop_existing = v; }
    if let Some(v) = ov.truncate { cfg.truncate = v; }
    if let Some(v) = ov.incremental { cfg.incremental = v; }
    if let Some(v) = &ov.incremental_column { cfg.incremental_column = v.clone(); }
    if let Some(v) = ov.include_views { cfg.include_views = v; }
    if let Some(v) = ov.include_routines { cfg.include_routines = v; }
    if let Some(v) = ov.include_triggers { cfg.include_triggers = v; }
    if let Some(v) = ov.dry_run { cfg.dry_run = v; }

    // Comma-separated lists.
    if let Some(v) = &ov.tables { cfg.tables = split_csv(v); }
    if let Some(v) = &ov.exclude_tables { cfg.exclude_tables = split_csv(v); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn defaults_match_python() {
        let c = TransferConfig::default();
        assert_eq!(c.source.host, "localhost");
        assert_eq!(c.source.port, 3306);
        assert_eq!(c.source.user, "root");
        assert_eq!(c.source.charset, "utf8mb4");
        assert!(!c.source.ssh.enabled);
        assert_eq!(c.source.ssh.port, 22);
        assert_eq!(c.chunk_size, 10_000);
        assert_eq!(c.workers, 4);
        assert!(!c.drop_existing);
        assert_eq!(c.incremental_column, "");
    }

    #[test]
    fn loads_yaml_with_destination_alias_and_options() {
        let path = Path::new("tests/config_fixtures/full.yaml");
        let c = load_config(Some(path)).unwrap();
        assert_eq!(c.source.host, "src.example.com");
        assert_eq!(c.dest.host, "dst.example.com"); // `destination:` key honored
        assert_eq!(c.dest.port, 3306); // default filled
        assert_eq!(c.tables, vec!["a", "b"]);
        assert_eq!(c.exclude_tables, vec!["c"]);
        assert_eq!(c.chunk_size, 5000);
        assert_eq!(c.workers, 8);
        assert!(c.drop_existing);
        assert!(c.include_views);
        // ssh block present without `enabled` => enabled defaults true (Python parity)
        assert!(c.source.ssh.enabled);
        assert_eq!(c.source.ssh.host, "gateway");
        assert_eq!(c.source.ssh.port, 22);
        // dest has no ssh block => disabled
        assert!(!c.dest.ssh.enabled);
    }

    #[test]
    fn missing_file_is_config_error() {
        let err = load_config(Some(Path::new("tests/config_fixtures/nope.yaml"))).unwrap_err();
        assert!(matches!(err, TransferError::Config(_)));
    }

    #[test]
    fn none_path_returns_defaults() {
        let c = load_config(None).unwrap();
        assert_eq!(c, TransferConfig::default());
    }

    #[test]
    fn validate_reports_missing_required_fields() {
        let c = TransferConfig::default(); // empty database/user-ok but db empty
        let errs = c.validate();
        assert!(errs.iter().any(|e| e == "source: database is required"));
        assert!(errs.iter().any(|e| e == "dest: database is required"));
    }

    #[test]
    fn validate_incremental_requires_column() {
        let mut c = TransferConfig::default();
        c.source.database = "d".into();
        c.dest.database = "d".into();
        c.incremental = true;
        let errs = c.validate();
        assert!(errs.iter().any(|e| e.contains("incremental-column is required")));
    }

    #[test]
    fn ssh_override_enables_ssh() {
        let mut c = TransferConfig::default();
        let ov = CliOverrides { source_ssh_host: Some("g".into()), ..Default::default() };
        apply_cli_overrides(&mut c, &ov);
        assert!(c.source.ssh.enabled);
        assert_eq!(c.source.ssh.host, "g");
    }

    #[test]
    fn overrides_split_comma_tables_and_apply_scalars() {
        let mut c = TransferConfig::default();
        let ov = CliOverrides {
            tables: Some("x, y ,z".into()),
            chunk_size: Some(99),
            dry_run: Some(true),
            ..Default::default()
        };
        apply_cli_overrides(&mut c, &ov);
        assert_eq!(c.tables, vec!["x", "y", "z"]);
        assert_eq!(c.chunk_size, 99);
        assert!(c.dry_run);
    }
}
