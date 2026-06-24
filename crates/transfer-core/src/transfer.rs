//! Orchestration: table resolution, inspect, diff. (run_transfer added in Task 8.)

use crate::config::TransferConfig;
use crate::connection::connect;
use crate::error::Result;
use crate::matcher::matches_pattern;
use crate::schema::{get_tables, get_triggers, get_views, get_routines, RoutineInfo, TableInfo};
use mysql_async::Conn;
use std::collections::BTreeSet;

/// Pure, server-independent table filter: applies include and exclude patterns
/// from `cfg` to an already-fetched list of tables.
///
/// Semantics (Python parity):
/// - If `cfg.tables` is non-empty, keep only tables whose name matches at
///   least one pattern via `matches_pattern`.
/// - Then drop any table whose name matches any `cfg.exclude_tables` pattern.
/// - An empty `cfg.tables` means "all tables" (no include filtering).
pub fn apply_table_filters(mut tables: Vec<TableInfo>, cfg: &TransferConfig) -> Vec<TableInfo> {
    if !cfg.tables.is_empty() {
        tables.retain(|t| matches_pattern(&t.name, &cfg.tables));
    }
    if !cfg.exclude_tables.is_empty() {
        tables.retain(|t| !matches_pattern(&t.name, &cfg.exclude_tables));
    }
    tables
}

pub async fn resolve_tables(conn: &mut Conn, cfg: &TransferConfig) -> Result<Vec<TableInfo>> {
    let tables = get_tables(conn).await?;
    Ok(apply_table_filters(tables, cfg))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Inspection {
    pub tables: Vec<TableInfo>,
    pub views: Vec<String>,
    pub routines: Vec<RoutineInfo>,
    pub triggers: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaDiff {
    pub source: Vec<String>,
    pub dest: Vec<String>,
}

impl SchemaDiff {
    pub fn source_only(&self) -> Vec<String> {
        let dest: BTreeSet<&String> = self.dest.iter().collect();
        let mut v: Vec<String> = self.source.iter().filter(|t| !dest.contains(t)).cloned().collect();
        v.sort();
        v
    }
    pub fn dest_only(&self) -> Vec<String> {
        let src: BTreeSet<&String> = self.source.iter().collect();
        let mut v: Vec<String> = self.dest.iter().filter(|t| !src.contains(t)).cloned().collect();
        v.sort();
        v
    }
    pub fn in_both(&self) -> Vec<String> {
        let dest: BTreeSet<&String> = self.dest.iter().collect();
        let mut v: Vec<String> = self.source.iter().filter(|t| dest.contains(t)).cloned().collect();
        v.sort();
        v
    }
}

pub async fn run_inspect(cfg: &TransferConfig) -> Result<Inspection> {
    let mut conn = connect(&cfg.source, None).await?;
    let inspection = Inspection {
        tables: get_tables(&mut conn).await?,
        views: get_views(&mut conn).await?,
        routines: get_routines(&mut conn).await?,
        triggers: get_triggers(&mut conn).await?,
    };
    conn.disconnect().await.ok();
    Ok(inspection)
}

pub async fn run_diff(cfg: &TransferConfig) -> Result<SchemaDiff> {
    let mut src = connect(&cfg.source, None).await?;
    let source: Vec<String> = get_tables(&mut src).await?.into_iter().map(|t| t.name).collect();
    src.disconnect().await.ok();

    let mut dst = connect(&cfg.dest, None).await?;
    let dest: Vec<String> = get_tables(&mut dst).await?.into_iter().map(|t| t.name).collect();
    dst.disconnect().await.ok();

    Ok(SchemaDiff { source, dest })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ti(name: &str) -> TableInfo {
        TableInfo {
            name: name.to_string(),
            rows: 0,
            size_mb: 0.0,
            engine: "InnoDB".into(),
            collation: "utf8mb4_general_ci".into(),
        }
    }

    fn names(tables: &[TableInfo]) -> Vec<&str> {
        tables.iter().map(|t| t.name.as_str()).collect()
    }

    fn cfg_with(tables: &[&str], exclude: &[&str]) -> TransferConfig {
        TransferConfig {
            tables: tables.iter().map(|s| s.to_string()).collect(),
            exclude_tables: exclude.iter().map(|s| s.to_string()).collect(),
            ..TransferConfig::default()
        }
    }

    #[test]
    fn empty_tables_returns_all() {
        let input = vec![ti("users"), ti("orders"), ti("audit_log")];
        let cfg = cfg_with(&[], &[]);
        let result = apply_table_filters(input, &cfg);
        assert_eq!(names(&result), vec!["users", "orders", "audit_log"]);
    }

    #[test]
    fn include_list_keeps_only_matches() {
        let input = vec![ti("users"), ti("orders"), ti("audit_log")];
        let cfg = cfg_with(&["users", "orders"], &[]);
        let result = apply_table_filters(input, &cfg);
        assert_eq!(names(&result), vec!["users", "orders"]);
    }

    #[test]
    fn wildcard_include_keeps_matching() {
        let input = vec![ti("django_session"), ti("django_content_type"), ti("users")];
        let cfg = cfg_with(&["django_*"], &[]);
        let result = apply_table_filters(input, &cfg);
        assert_eq!(names(&result), vec!["django_session", "django_content_type"]);
    }

    #[test]
    fn exclude_list_removes_matches() {
        let input = vec![ti("users"), ti("orders"), ti("audit_log")];
        let cfg = cfg_with(&[], &["audit_log"]);
        let result = apply_table_filters(input, &cfg);
        assert_eq!(names(&result), vec!["users", "orders"]);
    }

    #[test]
    fn wildcard_exclude_removes_matches() {
        let input = vec![ti("users"), ti("audit_log"), ti("audit_trail")];
        let cfg = cfg_with(&[], &["audit_*"]);
        let result = apply_table_filters(input, &cfg);
        assert_eq!(names(&result), vec!["users"]);
    }

    #[test]
    fn include_and_exclude_combined() {
        // include django_*, then exclude django_session specifically
        let input = vec![ti("django_session"), ti("django_content_type"), ti("users")];
        let cfg = cfg_with(&["django_*"], &["django_session"]);
        let result = apply_table_filters(input, &cfg);
        assert_eq!(names(&result), vec!["django_content_type"]);
    }

    #[test]
    fn case_insensitive_include() {
        let input = vec![ti("Users"), ti("ORDERS"), ti("audit_log")];
        let cfg = cfg_with(&["users", "orders"], &[]);
        let result = apply_table_filters(input, &cfg);
        assert_eq!(names(&result), vec!["Users", "ORDERS"]);
    }

    #[test]
    fn case_insensitive_exclude() {
        let input = vec![ti("Users"), ti("ORDERS"), ti("audit_log")];
        let cfg = cfg_with(&[], &["USERS"]);
        let result = apply_table_filters(input, &cfg);
        assert_eq!(names(&result), vec!["ORDERS", "audit_log"]);
    }

    #[test]
    fn empty_input_returns_empty() {
        let cfg = cfg_with(&["users"], &[]);
        let result = apply_table_filters(vec![], &cfg);
        assert!(result.is_empty());
    }
}
