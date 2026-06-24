//! Orchestration: table resolution, inspect, diff. (run_transfer added in Task 8.)

use crate::config::TransferConfig;
use crate::connection::connect;
use crate::error::Result;
use crate::matcher::matches_pattern;
use crate::schema::{get_tables, get_triggers, get_views, get_routines, RoutineInfo, TableInfo};
use mysql_async::Conn;
use std::collections::BTreeSet;

pub async fn resolve_tables(conn: &mut Conn, cfg: &TransferConfig) -> Result<Vec<TableInfo>> {
    let mut tables = get_tables(conn).await?;
    if !cfg.tables.is_empty() {
        tables.retain(|t| matches_pattern(&t.name, &cfg.tables));
    }
    if !cfg.exclude_tables.is_empty() {
        tables.retain(|t| !matches_pattern(&t.name, &cfg.exclude_tables));
    }
    Ok(tables)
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
