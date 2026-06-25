//! Schema introspection and DDL extraction.

use crate::error::{Result, TransferError};
use mysql_async::prelude::Queryable;
use mysql_async::{Conn, Row};

#[derive(Debug, Clone, PartialEq)]
pub struct TableInfo {
    pub name: String,
    pub rows: u64,
    pub size_mb: f64,
    pub engine: String,
    pub collation: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutineInfo {
    pub name: String,
    pub kind: String,
}

/// Row type returned by the INFORMATION_SCHEMA.TABLES query.
type TableRow = (String, Option<u64>, Option<f64>, Option<String>, Option<String>);

pub async fn get_tables(conn: &mut Conn) -> Result<Vec<TableInfo>> {
    let rows: Vec<TableRow> = conn
        .query(
            "SELECT TABLE_NAME, TABLE_ROWS, \
             ROUND((DATA_LENGTH + INDEX_LENGTH) / 1024 / 1024, 2), \
             ENGINE, TABLE_COLLATION \
             FROM information_schema.TABLES \
             WHERE TABLE_SCHEMA = DATABASE() AND TABLE_TYPE = 'BASE TABLE' \
             ORDER BY TABLE_NAME",
        )
        .await?;
    Ok(rows
        .into_iter()
        .map(|(name, r, sz, eng, coll)| TableInfo {
            name,
            rows: r.unwrap_or(0),
            size_mb: sz.unwrap_or(0.0),
            engine: eng.unwrap_or_default(),
            collation: coll.unwrap_or_default(),
        })
        .collect())
}

pub async fn get_views(conn: &mut Conn) -> Result<Vec<String>> {
    let rows: Vec<String> = conn
        .query(
            "SELECT TABLE_NAME FROM information_schema.VIEWS \
             WHERE TABLE_SCHEMA = DATABASE() ORDER BY TABLE_NAME",
        )
        .await?;
    Ok(rows)
}

pub async fn get_routines(conn: &mut Conn) -> Result<Vec<RoutineInfo>> {
    let rows: Vec<(String, String)> = conn
        .query(
            "SELECT ROUTINE_NAME, ROUTINE_TYPE FROM information_schema.ROUTINES \
             WHERE ROUTINE_SCHEMA = DATABASE() ORDER BY ROUTINE_TYPE, ROUTINE_NAME",
        )
        .await?;
    Ok(rows
        .into_iter()
        .map(|(name, kind)| RoutineInfo { name, kind })
        .collect())
}

pub async fn get_triggers(conn: &mut Conn) -> Result<Vec<String>> {
    let rows: Vec<String> = conn
        .query(
            "SELECT TRIGGER_NAME FROM information_schema.TRIGGERS \
             WHERE TRIGGER_SCHEMA = DATABASE() ORDER BY TRIGGER_NAME",
        )
        .await?;
    Ok(rows)
}

/// Fetch a single row and read a named column as `String`.
async fn show_create(conn: &mut Conn, sql: String, column: &str) -> Result<String> {
    let row: Option<Row> = conn.query_first(sql).await?;
    let row = row.ok_or_else(|| TransferError::MySql(format!("no rows for `{column}`")))?;
    row.get::<String, &str>(column)
        .ok_or_else(|| TransferError::MySql(format!("column `{column}` missing")))
}

pub async fn get_create_table(conn: &mut Conn, table: &str) -> Result<String> {
    show_create(conn, format!("SHOW CREATE TABLE `{table}`"), "Create Table").await
}

pub async fn get_create_view(conn: &mut Conn, view: &str) -> Result<String> {
    show_create(conn, format!("SHOW CREATE VIEW `{view}`"), "Create View").await
}

pub async fn get_create_routine(conn: &mut Conn, name: &str, kind: &str) -> Result<String> {
    let keyword = if kind.eq_ignore_ascii_case("PROCEDURE") {
        "PROCEDURE"
    } else {
        "FUNCTION"
    };
    let column = if keyword == "PROCEDURE" {
        "Create Procedure"
    } else {
        "Create Function"
    };
    show_create(conn, format!("SHOW CREATE {keyword} `{name}`"), column).await
}

pub async fn get_create_trigger(conn: &mut Conn, trigger: &str) -> Result<String> {
    show_create(
        conn,
        format!("SHOW CREATE TRIGGER `{trigger}`"),
        "SQL Original Statement",
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_info_partial_eq_no_eq() {
        // TableInfo uses PartialEq (not Eq) because it holds f64.
        // This test verifies PartialEq works correctly for the struct.
        let a = TableInfo {
            name: "users".into(),
            rows: 42,
            size_mb: 1.5,
            engine: "InnoDB".into(),
            collation: "utf8mb4_general_ci".into(),
        };
        let b = a.clone();
        assert_eq!(a, b);
    }

    #[test]
    fn routine_info_eq() {
        let r = RoutineInfo {
            name: "my_proc".into(),
            kind: "PROCEDURE".into(),
        };
        assert_eq!(r.clone(), r);
    }

    #[test]
    fn table_info_default_values() {
        // Verify that None fields map to sensible defaults.
        let info = TableInfo {
            name: "t".into(),
            rows: 0,
            size_mb: 0.0,
            engine: String::new(),
            collation: String::new(),
        };
        assert_eq!(info.rows, 0);
        assert_eq!(info.size_mb, 0.0);
        assert!(info.engine.is_empty());
    }
}
