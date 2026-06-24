//! CLI argument model (clap) and config assembly.
#![allow(dead_code)]

use clap::{Args, Parser, Subcommand};
use std::path::{Path, PathBuf};
use transfer_core::{apply_cli_overrides, load_config, CliOverrides, TransferConfig};

#[derive(Parser)]
#[command(
    name = "mysql-transfer",
    version,
    about = "Transfer MySQL databases (schema + data) between servers."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Transfer schema and data from source to destination.
    Transfer(TransferArgs),
    /// Transfer schema only (tables, views, routines, triggers).
    Schema(TransferArgs),
    /// Transfer data only (assumes schema exists at destination).
    Data(TransferArgs),
    /// Inspect the source database.
    Inspect(CommonArgs),
    /// Compare source and destination schemas.
    Diff(CommonArgs),
}

#[derive(Args, Clone)]
pub struct CommonArgs {
    #[arg(short = 'c', long = "config")]
    pub config_file: Option<PathBuf>,
    #[arg(long)]
    pub source_host: Option<String>,
    #[arg(long)]
    pub source_port: Option<u16>,
    #[arg(long)]
    pub source_user: Option<String>,
    #[arg(long)]
    pub source_password: Option<String>,
    #[arg(long)]
    pub source_db: Option<String>,
    #[arg(long)]
    pub source_ssh_host: Option<String>,
    #[arg(long)]
    pub source_ssh_port: Option<u16>,
    #[arg(long)]
    pub source_ssh_user: Option<String>,
    #[arg(long)]
    pub source_ssh_password: Option<String>,
    #[arg(long)]
    pub source_ssh_key: Option<String>,
    #[arg(long)]
    pub dest_host: Option<String>,
    #[arg(long)]
    pub dest_port: Option<u16>,
    #[arg(long)]
    pub dest_user: Option<String>,
    #[arg(long)]
    pub dest_password: Option<String>,
    #[arg(long)]
    pub dest_db: Option<String>,
    #[arg(long)]
    pub dest_ssh_host: Option<String>,
    #[arg(long)]
    pub dest_ssh_port: Option<u16>,
    #[arg(long)]
    pub dest_ssh_user: Option<String>,
    #[arg(long)]
    pub dest_ssh_password: Option<String>,
    #[arg(long)]
    pub dest_ssh_key: Option<String>,
}

impl CommonArgs {
    pub fn config_path(&self) -> Option<&Path> {
        self.config_file.as_deref()
    }

    pub fn to_overrides(&self) -> CliOverrides {
        CliOverrides {
            source_host: self.source_host.clone(),
            source_port: self.source_port,
            source_user: self.source_user.clone(),
            source_password: self.source_password.clone(),
            source_db: self.source_db.clone(),
            source_ssh_host: self.source_ssh_host.clone(),
            source_ssh_port: self.source_ssh_port,
            source_ssh_user: self.source_ssh_user.clone(),
            source_ssh_password: self.source_ssh_password.clone(),
            source_ssh_key: self.source_ssh_key.clone(),
            dest_host: self.dest_host.clone(),
            dest_port: self.dest_port,
            dest_user: self.dest_user.clone(),
            dest_password: self.dest_password.clone(),
            dest_db: self.dest_db.clone(),
            dest_ssh_host: self.dest_ssh_host.clone(),
            dest_ssh_port: self.dest_ssh_port,
            dest_ssh_user: self.dest_ssh_user.clone(),
            dest_ssh_password: self.dest_ssh_password.clone(),
            dest_ssh_key: self.dest_ssh_key.clone(),
            ..Default::default()
        }
    }
}

#[derive(Args, Clone)]
pub struct TransferArgs {
    #[command(flatten)]
    pub common: CommonArgs,
    /// Interactively select tables to transfer.
    #[arg(short = 's', long)]
    pub select: bool,
    #[arg(long)]
    pub tables: Option<String>,
    #[arg(long)]
    pub exclude_tables: Option<String>,
    #[arg(long)]
    pub chunk_size: Option<usize>,
    #[arg(long)]
    pub workers: Option<usize>,
    #[arg(long)]
    pub drop_existing: bool,
    #[arg(long)]
    pub truncate: bool,
    #[arg(long)]
    pub incremental: bool,
    #[arg(long)]
    pub incremental_column: Option<String>,
    #[arg(long)]
    pub include_views: bool,
    #[arg(long)]
    pub include_routines: bool,
    #[arg(long)]
    pub include_triggers: bool,
    #[arg(long)]
    pub dry_run: bool,
}

fn flag(set: bool) -> Option<bool> {
    if set { Some(true) } else { None }
}

impl TransferArgs {
    pub fn to_overrides(&self) -> CliOverrides {
        let mut ov = self.common.to_overrides();
        ov.tables = self.tables.clone();
        ov.exclude_tables = self.exclude_tables.clone();
        ov.chunk_size = self.chunk_size;
        ov.workers = self.workers;
        ov.drop_existing = flag(self.drop_existing);
        ov.truncate = flag(self.truncate);
        ov.incremental = flag(self.incremental);
        ov.incremental_column = self.incremental_column.clone();
        ov.include_views = flag(self.include_views);
        ov.include_routines = flag(self.include_routines);
        ov.include_triggers = flag(self.include_triggers);
        ov.dry_run = flag(self.dry_run);
        ov
    }
}

pub fn build_config(config_file: Option<&Path>, ov: &CliOverrides) -> TransferConfig {
    let mut cfg = match load_config(config_file) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    };
    apply_cli_overrides(&mut cfg, ov);
    let errs = cfg.validate();
    if !errs.is_empty() {
        eprintln!("Configuration errors:");
        for e in errs {
            eprintln!("  \u{2022} {e}");
        }
        std::process::exit(1);
    }
    cfg
}

#[cfg(test)]
mod tests {
    use super::*;

    fn common() -> CommonArgs {
        CommonArgs {
            config_file: None,
            source_host: Some("sh".into()),
            source_port: None,
            source_user: Some("su".into()),
            source_password: None,
            source_db: Some("sd".into()),
            source_ssh_host: None,
            source_ssh_port: None,
            source_ssh_user: None,
            source_ssh_password: None,
            source_ssh_key: None,
            dest_host: Some("dh".into()),
            dest_port: None,
            dest_user: Some("du".into()),
            dest_password: None,
            dest_db: Some("dd".into()),
            dest_ssh_host: None,
            dest_ssh_port: None,
            dest_ssh_user: None,
            dest_ssh_password: None,
            dest_ssh_key: None,
        }
    }

    #[test]
    fn transfer_flags_map_to_some_only_when_set() {
        let args = TransferArgs {
            common: common(),
            select: false,
            tables: Some("a,b".into()),
            exclude_tables: None,
            chunk_size: Some(50),
            workers: None,
            drop_existing: true,
            truncate: false,
            incremental: false,
            incremental_column: None,
            include_views: false,
            include_routines: false,
            include_triggers: false,
            dry_run: true,
        };
        let ov = args.to_overrides();
        assert_eq!(ov.tables.as_deref(), Some("a,b"));
        assert_eq!(ov.chunk_size, Some(50));
        assert_eq!(ov.drop_existing, Some(true)); // flag present
        assert_eq!(ov.truncate, None); // flag absent => leave file value
        assert_eq!(ov.dry_run, Some(true));
    }

    #[test]
    fn build_config_applies_overrides_and_passes_validation() {
        let ov = common().to_overrides();
        let cfg = build_config(None, &ov);
        assert_eq!(cfg.source.host, "sh");
        assert_eq!(cfg.source.database, "sd");
        assert_eq!(cfg.dest.host, "dh");
        assert_eq!(cfg.dest.database, "dd");
    }

    #[test]
    fn parses_transfer_subcommand_flags() {
        let cli = Cli::try_parse_from([
            "mysql-transfer", "transfer",
            "--source-host", "sh", "--source-db", "sd",
            "--dest-host", "dh", "--dest-db", "dd",
            "--drop-existing", "--chunk-size", "500", "-s",
        ])
        .expect("should parse");
        let Command::Transfer(args) = cli.command else {
            panic!("expected Transfer variant");
        };
        assert_eq!(args.common.source_host.as_deref(), Some("sh"));
        assert_eq!(args.common.source_db.as_deref(), Some("sd"));
        assert_eq!(args.common.dest_host.as_deref(), Some("dh"));
        assert_eq!(args.common.dest_db.as_deref(), Some("dd"));
        assert!(args.drop_existing);
        assert_eq!(args.chunk_size, Some(500));
        assert!(args.select);
    }

    #[test]
    fn parses_transfer_without_optional_flags_yields_false_and_none() {
        let cli = Cli::try_parse_from([
            "mysql-transfer", "transfer",
            "--source-host", "sh", "--source-db", "sd",
            "--dest-host", "dh", "--dest-db", "dd",
        ])
        .expect("should parse");
        let Command::Transfer(args) = cli.command else {
            panic!("expected Transfer variant");
        };
        // Boolean flags absent → false (not-set invariant at the parse level)
        assert!(!args.drop_existing);
        assert!(!args.truncate);
        assert!(!args.dry_run);
        assert!(!args.select);
        // Value options absent → None
        assert_eq!(args.chunk_size, None);
        assert_eq!(args.workers, None);
        assert_eq!(args.tables, None);
    }
}
