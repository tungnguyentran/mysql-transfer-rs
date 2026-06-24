//! Chunked / streaming data transfer.

use crate::error::Result;
use mysql_async::prelude::Queryable;
use mysql_async::{Conn, Row};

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
}
