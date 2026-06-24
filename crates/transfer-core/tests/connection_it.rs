//! Live-MySQL tests. Run with: cargo test -p transfer-core -- --ignored
//! (expects a MySQL reachable per the env vars; see testcontainers note in the plan).

use transfer_core::{connect, test_connection, ConnectionConfig};

fn local_cfg() -> ConnectionConfig {
    ConnectionConfig {
        host: std::env::var("IT_MYSQL_HOST").unwrap_or_else(|_| "127.0.0.1".into()),
        port: std::env::var("IT_MYSQL_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(3306),
        user: std::env::var("IT_MYSQL_USER").unwrap_or_else(|_| "root".into()),
        password: std::env::var("IT_MYSQL_PASS").unwrap_or_else(|_| "root".into()),
        database: std::env::var("IT_MYSQL_DB").unwrap_or_else(|_| "mysql".into()),
        charset: "utf8mb4".into(),
        ssh: Default::default(),
    }
}

#[tokio::test]
#[ignore = "requires live MySQL"]
async fn connects_and_selects_one() {
    use mysql_async::prelude::Queryable;
    let mut conn = connect(&local_cfg(), None).await.expect("connect");
    let one: Option<i64> = conn.query_first("SELECT 1").await.unwrap();
    assert_eq!(one, Some(1));
}

#[tokio::test]
#[ignore = "requires live MySQL"]
async fn test_connection_reports_success() {
    let (ok, msg) = test_connection(&local_cfg()).await;
    assert!(ok, "expected success, got: {msg}");
    assert!(msg.contains("successful"));
}
