//! Chunked / streaming data transfer.

use crate::config::{ConnectionConfig, TransferConfig};
use crate::connection::connect;
use crate::error::Result;
use crate::event::{EventSink, Level, TableStats, TransferEvent};
use futures_util::StreamExt;
use mysql_async::prelude::Queryable;
use mysql_async::{Conn, Params, Row, Value};
use std::future::Future;
use std::time::Duration;

pub fn build_insert_sql(table: &str, columns: &[String], upsert: bool) -> String {
    let cols = columns
        .iter()
        .map(|c| format!("`{c}`"))
        .collect::<Vec<_>>()
        .join(", ");
    let placeholders = vec!["?"; columns.len()].join(", ");
    let keyword = if upsert { "REPLACE" } else { "INSERT IGNORE" };
    format!("{keyword} INTO `{table}` ({cols}) VALUES ({placeholders})")
}

pub fn intersect_columns(source: &[String], dest: &[String]) -> Vec<String> {
    if dest.is_empty() {
        return source.to_vec();
    }
    let dest_set: std::collections::HashSet<&String> = dest.iter().collect();
    source.iter().filter(|c| dest_set.contains(c)).cloned().collect()
}

pub async fn get_columns(conn: &mut Conn, table: &str) -> Result<Vec<String>> {
    let rows: Vec<Row> = conn.query(format!("SHOW COLUMNS FROM `{table}`")).await?;
    Ok(rows
        .iter()
        .filter_map(|r| r.get::<String, &str>("Field"))
        .collect())
}

pub async fn get_row_count(conn: &mut Conn, table: &str) -> Result<u64> {
    let n: Option<u64> = conn
        .query_first(format!("SELECT COUNT(*) FROM `{table}`"))
        .await?;
    Ok(n.unwrap_or(0))
}

#[allow(clippy::too_many_arguments)]
pub async fn transfer_table(
    source_cfg: &ConnectionConfig,
    dest_cfg: &ConnectionConfig,
    table: &str,
    total_rows: u64,
    cfg: &TransferConfig,
    sink: &EventSink,
    source_addr: Option<(String, u16)>,
    dest_addr: Option<(String, u16)>,
) -> Result<TableStats> {
    let mut stats = TableStats {
        table: table.to_string(),
        rows_transferred: 0,
        chunks: 0,
        error: None,
    };

    let mut source = connect(source_cfg, source_addr).await?;
    let mut dest = connect(dest_cfg, dest_addr).await?;

    // Column intersection (schema-drift safety).
    let source_cols = get_columns(&mut source, table).await?;
    let dest_cols = get_columns(&mut dest, table).await?;
    let columns = intersect_columns(&source_cols, &dest_cols);
    if columns.is_empty() {
        stats.error = Some("No columns found".into());
        return Ok(stats);
    }

    sink.send(TransferEvent::TableStarted {
        table: table.to_string(),
        total_rows,
    });

    // Dry-run: count only.
    if cfg.dry_run {
        let count = get_row_count(&mut source, table).await?;
        stats.rows_transferred = count;
        sink.log(Level::DryRun, format!("Would transfer {count} rows from `{table}`"));
        return Ok(stats);
    }

    // Truncate if requested (non-incremental).
    if cfg.truncate && !cfg.incremental {
        dest.query_drop(format!("TRUNCATE TABLE `{table}`")).await?;
    }

    let insert_sql = build_insert_sql(table, &columns, cfg.incremental);

    // Incremental: stream only rows beyond the destination's current MAX(column).
    let mut where_value: Option<Value> = None;
    let mut query = format!("SELECT * FROM `{table}`");
    if cfg.incremental && !cfg.incremental_column.is_empty() {
        let col = &cfg.incremental_column;
        let max: Option<Value> = dest
            .query_first(format!("SELECT MAX(`{col}`) FROM `{table}`"))
            .await
            .ok()
            .flatten();
        if let Some(v) = max {
            if v != Value::NULL {
                query.push_str(&format!(" WHERE `{col}` > ?"));
                where_value = Some(v);
            }
        }
    }

    // Optimise destination for bulk loading.
    for stmt in [
        "SET FOREIGN_KEY_CHECKS = 0",
        "SET UNIQUE_CHECKS = 0",
        "SET AUTOCOMMIT = 0",
        "SET sql_mode = ''",
    ] {
        dest.query_drop(stmt).await?;
    }

    let params = match &where_value {
        Some(v) => Params::Positional(vec![v.clone()]),
        None => Params::Empty,
    };
    let mut stream = source.exec_stream::<Row, _, _>(query, params).await?;

    let mut batch: Vec<Vec<Value>> = Vec::with_capacity(cfg.chunk_size);
    while let Some(row) = stream.next().await {
        let row = row?;
        let values: Vec<Value> = columns
            .iter()
            .map(|c| row.get::<Value, &str>(c.as_str()).unwrap_or(Value::NULL))
            .collect();
        batch.push(values);

        if batch.len() >= cfg.chunk_size {
            flush(&mut dest, &insert_sql, &mut batch, table, sink, &mut stats).await?;
        }
    }
    drop(stream);
    if !batch.is_empty() {
        flush(&mut dest, &insert_sql, &mut batch, table, sink, &mut stats).await?;
    }

    // Restore destination settings.
    for stmt in [
        "SET FOREIGN_KEY_CHECKS = 1",
        "SET UNIQUE_CHECKS = 1",
        "SET AUTOCOMMIT = 1",
    ] {
        dest.query_drop(stmt).await?;
    }

    source.disconnect().await.ok();
    dest.disconnect().await.ok();
    Ok(stats)
}

async fn flush(
    dest: &mut Conn,
    insert_sql: &str,
    batch: &mut Vec<Vec<Value>>,
    table: &str,
    sink: &EventSink,
    stats: &mut TableStats,
) -> Result<()> {
    let n = batch.len() as u64;
    dest.exec_batch(insert_sql, batch.drain(..).map(Params::Positional)).await?;
    dest.query_drop("COMMIT").await?;
    stats.rows_transferred += n;
    stats.chunks += 1;
    sink.send(TransferEvent::ChunkInserted {
        table: table.to_string(),
        rows: n,
    });
    Ok(())
}

pub async fn with_retry<F, Fut>(table: &str, sink: &EventSink, mut op: F) -> TableStats
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<TableStats>>,
{
    let max: u64 = 3;
    for attempt in 1..=max {
        match op().await {
            Ok(stats) => return stats,
            Err(e) => {
                if attempt < max {
                    let wait = 5 * attempt;
                    sink.log(Level::Warn, format!("`{table}`: {e} — retrying in {wait}s..."));
                    tokio::time::sleep(Duration::from_secs(wait)).await;
                } else {
                    return TableStats {
                        table: table.to_string(),
                        rows_transferred: 0,
                        chunks: 0,
                        error: Some(e.to_string()),
                    };
                }
            }
        }
    }
    TableStats {
        table: table.to_string(),
        rows_transferred: 0,
        chunks: 0,
        error: Some("Unknown error".into()),
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn transfer_table_with_retry(
    source_cfg: &ConnectionConfig,
    dest_cfg: &ConnectionConfig,
    table: &str,
    total_rows: u64,
    cfg: &TransferConfig,
    sink: &EventSink,
    source_addr: Option<(String, u16)>,
    dest_addr: Option<(String, u16)>,
) -> TableStats {
    with_retry(table, sink, || {
        transfer_table(
            source_cfg,
            dest_cfg,
            table,
            total_rows,
            cfg,
            sink,
            source_addr.clone(),
            dest_addr.clone(),
        )
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cols(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn insert_ignore_when_not_upsert() {
        let sql = build_insert_sql("users", &cols(&["id", "name"]), false);
        assert_eq!(sql, "INSERT IGNORE INTO `users` (`id`, `name`) VALUES (?, ?)");
    }

    #[test]
    fn replace_when_upsert() {
        let sql = build_insert_sql("users", &cols(&["id"]), true);
        assert_eq!(sql, "REPLACE INTO `users` (`id`) VALUES (?)");
    }

    #[test]
    fn intersection_preserves_source_order() {
        let got = intersect_columns(&cols(&["a", "b", "c"]), &cols(&["c", "a"]));
        assert_eq!(got, cols(&["a", "c"]));
    }

    #[test]
    fn empty_dest_returns_all_source() {
        let got = intersect_columns(&cols(&["a", "b"]), &cols(&[]));
        assert_eq!(got, cols(&["a", "b"]));
    }

    use crate::error::TransferError;
    use std::cell::Cell;

    #[tokio::test(start_paused = true)]
    async fn retry_returns_first_success_without_retrying() {
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let sink = crate::event::EventSink::new(tx);
        let calls = Cell::new(0);
        let stats = super::with_retry("t", &sink, || {
            calls.set(calls.get() + 1);
            async {
                Ok(crate::event::TableStats {
                    table: "t".into(),
                    rows_transferred: 5,
                    chunks: 1,
                    error: None,
                })
            }
        })
        .await;
        assert_eq!(calls.get(), 1);
        assert_eq!(stats.rows_transferred, 5);
        assert!(stats.error.is_none());
    }

    #[tokio::test(start_paused = true)]
    async fn retry_captures_error_after_three_failures() {
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let sink = crate::event::EventSink::new(tx);
        let calls = Cell::new(0);
        let stats = super::with_retry("t", &sink, || {
            calls.set(calls.get() + 1);
            async { Err::<crate::event::TableStats, _>(TransferError::MySql("boom".into())) }
        })
        .await;
        assert_eq!(calls.get(), 3);
        assert_eq!(stats.error.as_deref(), Some("mysql error: boom"));
    }
}
