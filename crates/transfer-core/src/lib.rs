pub mod config;
pub mod connection;
pub mod data;
pub mod error;
pub mod event;
pub mod matcher;
pub mod schema;
pub mod schema_transfer;
pub mod ssh_tunnel;
pub mod transfer;

pub use config::{
    apply_cli_overrides, load_config, CliOverrides, ConnectionConfig, SshConfig, TransferConfig,
};
pub use connection::{connect, test_connection};
pub use data::{build_insert_sql, get_columns, get_row_count, intersect_columns, transfer_table};
pub use error::{Result, TransferError};
pub use event::{EventSink, Level, TableStats, TransferEvent, TransferSummary};
pub use matcher::matches_pattern;
pub use schema::{RoutineInfo, TableInfo};
pub use schema_transfer::transfer_schema;
pub use ssh_tunnel::{open_tunnel, Tunnel};
pub use transfer::{resolve_tables, run_diff, run_inspect, run_transfer, Inspection, SchemaDiff};
