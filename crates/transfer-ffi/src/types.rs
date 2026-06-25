use transfer_core as core;

#[derive(Clone, uniffi::Record)]
pub struct SshConfig {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: Option<String>,
    pub key_file: Option<String>,
    pub key_password: Option<String>,
}

#[derive(Clone, uniffi::Record)]
pub struct ConnectionConfig {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub database: String,
    pub charset: String,
    pub ssh: SshConfig,
}

#[derive(Clone, uniffi::Record)]
pub struct TransferConfig {
    pub source: ConnectionConfig,
    pub dest: ConnectionConfig,
    pub tables: Vec<String>,
    pub exclude_tables: Vec<String>,
    pub chunk_size: u32,
    pub workers: u32,
    pub drop_existing: bool,
    pub truncate: bool,
    pub incremental: bool,
    pub incremental_column: String,
    pub include_views: bool,
    pub include_routines: bool,
    pub include_triggers: bool,
    pub dry_run: bool,
}

#[derive(Clone, uniffi::Enum)]
pub enum Level {
    Info,
    Warn,
    DryRun,
}

#[derive(Clone, uniffi::Record)]
pub struct TableStats {
    pub table: String,
    pub rows_transferred: u64,
    pub chunks: u64,
    pub error: Option<String>,
}

#[derive(Clone, uniffi::Record)]
pub struct TransferSummary {
    pub stats: Vec<TableStats>,
    pub total_rows: u64,
    pub errors: u64,
    pub elapsed_secs: f64,
    pub rows_per_sec: f64,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct TableInfo {
    pub name: String,
    pub rows: u64,
    pub size_mb: f64,
    pub engine: String,
    pub collation: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct RoutineInfo {
    pub name: String,
    pub kind: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct Inspection {
    pub tables: Vec<TableInfo>,
    pub views: Vec<String>,
    pub routines: Vec<RoutineInfo>,
    pub triggers: Vec<String>,
}

#[derive(Clone, uniffi::Record)]
pub struct SchemaDiff {
    pub source_only: Vec<String>,
    pub dest_only: Vec<String>,
    pub in_both: Vec<String>,
}

#[derive(Clone, uniffi::Enum)]
pub enum TransferEvent {
    Phase { name: String },
    TableCounted { table: String, rows: u64 },
    TableStarted { table: String, total_rows: u64 },
    ChunkInserted { table: String, rows: u64 },
    TableCompleted { stats: TableStats },
    Log { level: Level, message: String },
    Summary { summary: TransferSummary },
}

#[derive(Clone, uniffi::Record)]
pub struct ConnectionTestResult {
    pub success: bool,
    pub message: String,
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum TransferError {
    #[error("config: {0}")]
    Config(String),
    #[error("ssh: {0}")]
    Ssh(String),
    #[error("mysql: {0}")]
    MySql(String),
    #[error("io: {0}")]
    Io(String),
}

// ---- conversions: ffi -> core (inbound config) ----
impl From<SshConfig> for core::SshConfig {
    fn from(s: SshConfig) -> Self {
        core::SshConfig {
            enabled: s.enabled,
            host: s.host,
            port: s.port,
            user: s.user,
            password: s.password,
            key_file: s.key_file,
            key_password: s.key_password,
        }
    }
}

impl From<ConnectionConfig> for core::ConnectionConfig {
    fn from(c: ConnectionConfig) -> Self {
        core::ConnectionConfig {
            host: c.host,
            port: c.port,
            user: c.user,
            password: c.password,
            database: c.database,
            charset: c.charset,
            ssh: c.ssh.into(),
        }
    }
}

impl From<TransferConfig> for core::TransferConfig {
    fn from(c: TransferConfig) -> Self {
        core::TransferConfig {
            source: c.source.into(),
            dest: c.dest.into(),
            tables: c.tables,
            exclude_tables: c.exclude_tables,
            // core uses usize; FFI uses u32 — cast is lossless for practical sizes
            chunk_size: c.chunk_size as usize,
            workers: c.workers as usize,
            drop_existing: c.drop_existing,
            truncate: c.truncate,
            incremental: c.incremental,
            incremental_column: c.incremental_column,
            include_views: c.include_views,
            include_routines: c.include_routines,
            include_triggers: c.include_triggers,
            dry_run: c.dry_run,
        }
    }
}

// ---- conversions: core -> ffi (outbound results/events) ----
impl From<core::SshConfig> for SshConfig {
    fn from(s: core::SshConfig) -> Self {
        SshConfig {
            enabled: s.enabled,
            host: s.host,
            port: s.port,
            user: s.user,
            password: s.password,
            key_file: s.key_file,
            key_password: s.key_password,
        }
    }
}

impl From<core::ConnectionConfig> for ConnectionConfig {
    fn from(c: core::ConnectionConfig) -> Self {
        ConnectionConfig {
            host: c.host,
            port: c.port,
            user: c.user,
            password: c.password,
            database: c.database,
            charset: c.charset,
            ssh: c.ssh.into(),
        }
    }
}

impl From<core::Level> for Level {
    fn from(l: core::Level) -> Self {
        match l {
            core::Level::Info => Level::Info,
            core::Level::Warn => Level::Warn,
            core::Level::DryRun => Level::DryRun,
        }
    }
}

impl From<core::TableStats> for TableStats {
    fn from(s: core::TableStats) -> Self {
        TableStats {
            table: s.table,
            rows_transferred: s.rows_transferred,
            chunks: s.chunks,
            error: s.error,
        }
    }
}

impl From<core::TransferSummary> for TransferSummary {
    fn from(s: core::TransferSummary) -> Self {
        TransferSummary {
            stats: s.stats.into_iter().map(Into::into).collect(),
            total_rows: s.total_rows,
            errors: s.errors,
            elapsed_secs: s.elapsed_secs,
            rows_per_sec: s.rows_per_sec,
        }
    }
}

impl From<core::TableInfo> for TableInfo {
    fn from(t: core::TableInfo) -> Self {
        TableInfo {
            name: t.name,
            rows: t.rows,
            size_mb: t.size_mb,
            engine: t.engine,
            collation: t.collation,
        }
    }
}

impl From<core::RoutineInfo> for RoutineInfo {
    fn from(r: core::RoutineInfo) -> Self {
        RoutineInfo { name: r.name, kind: r.kind }
    }
}

impl From<core::Inspection> for Inspection {
    fn from(i: core::Inspection) -> Self {
        Inspection {
            tables: i.tables.into_iter().map(Into::into).collect(),
            views: i.views,
            routines: i.routines.into_iter().map(Into::into).collect(),
            triggers: i.triggers,
        }
    }
}

impl From<core::SchemaDiff> for SchemaDiff {
    fn from(d: core::SchemaDiff) -> Self {
        // core::SchemaDiff has `source` and `dest` Vec<String> fields, with
        // source_only()/dest_only()/in_both() as computed methods. We map those
        // to the flat FFI fields Swift expects.
        SchemaDiff {
            source_only: d.source_only(),
            dest_only: d.dest_only(),
            in_both: d.in_both(),
        }
    }
}

impl From<core::TransferEvent> for TransferEvent {
    fn from(e: core::TransferEvent) -> Self {
        match e {
            // core::TransferEvent::Phase is a tuple variant Phase(String)
            core::TransferEvent::Phase(name) => TransferEvent::Phase { name },
            core::TransferEvent::TableCounted { table, rows } => {
                TransferEvent::TableCounted { table, rows }
            }
            core::TransferEvent::TableStarted { table, total_rows } => {
                TransferEvent::TableStarted { table, total_rows }
            }
            core::TransferEvent::ChunkInserted { table, rows } => {
                TransferEvent::ChunkInserted { table, rows }
            }
            // core::TransferEvent::TableCompleted is a tuple variant TableCompleted(TableStats)
            core::TransferEvent::TableCompleted(s) => {
                TransferEvent::TableCompleted { stats: s.into() }
            }
            core::TransferEvent::Log { level, message } => {
                TransferEvent::Log { level: level.into(), message }
            }
            // core::TransferEvent::Summary is a tuple variant Summary(TransferSummary)
            core::TransferEvent::Summary(s) => TransferEvent::Summary { summary: s.into() },
        }
    }
}

impl From<core::TransferError> for TransferError {
    fn from(e: core::TransferError) -> Self {
        match e {
            core::TransferError::Config(m) => TransferError::Config(m),
            core::TransferError::Ssh(m) => TransferError::Ssh(m),
            core::TransferError::MySql(m) => TransferError::MySql(m),
            // core::TransferError::Io wraps std::io::Error (via #[from])
            // We flatten to String for the FFI boundary.
            core::TransferError::Io(io_err) => TransferError::Io(io_err.to_string()),
        }
    }
}
