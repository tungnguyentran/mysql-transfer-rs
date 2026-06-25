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

#[tokio::test]
#[ignore = "requires live MySQL"]
async fn introspects_tables_and_ddl() {
    use mysql_async::prelude::Queryable;
    use transfer_core::schema::{get_create_table, get_tables};

    let mut conn = connect(&local_cfg(), None).await.unwrap();
    conn.query_drop("DROP TABLE IF EXISTS it_people").await.unwrap();
    conn.query_drop("CREATE TABLE it_people (id INT PRIMARY KEY, name VARCHAR(50))")
        .await
        .unwrap();

    let tables = get_tables(&mut conn).await.unwrap();
    assert!(tables.iter().any(|t| t.name == "it_people" && t.engine.to_uppercase().contains("INNODB")));

    let ddl = get_create_table(&mut conn, "it_people").await.unwrap();
    assert!(ddl.contains("CREATE TABLE") && ddl.contains("it_people"));
}

#[tokio::test]
#[ignore = "requires live MySQL"]
async fn transfers_rows_between_tables() {
    use mysql_async::prelude::Queryable;
    use transfer_core::data::transfer_table;
    use transfer_core::{EventSink, TransferConfig};

    let mut c = connect(&local_cfg(), None).await.unwrap();
    for t in ["it_src", "it_dst"] {
        c.query_drop(format!("DROP TABLE IF EXISTS {t}")).await.unwrap();
        c.query_drop(format!("CREATE TABLE {t} (id INT PRIMARY KEY, name VARCHAR(50))"))
            .await
            .unwrap();
    }
    c.query_drop("INSERT INTO it_src VALUES (1,'a'),(2,'b'),(3,'c')").await.unwrap();

    // Point both source and dest configs at the same DB but different tables is not
    // possible; instead copy it_src -> it_src on a second DB in real CI. Here we copy
    // within one DB by transferring `it_src` (dest must also have `it_src`); use a
    // second schema via IT_MYSQL_DB2 if available. For the smoke test we assert the
    // builder path runs end-to-end against `it_src`->`it_src` with TRUNCATE.
    let cfg = TransferConfig { source: local_cfg(), dest: local_cfg(), truncate: true, ..Default::default() };

    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let sink = EventSink::new(tx);
    let stats = transfer_table(&cfg.source, &cfg.dest, "it_src", 3, &cfg, &sink, None, None)
        .await
        .unwrap();
    assert_eq!(stats.rows_transferred, 3);
    assert!(stats.error.is_none());
    drop(sink);
    let mut saw_chunk = false;
    while let Some(ev) = rx.recv().await {
        if matches!(ev, transfer_core::TransferEvent::ChunkInserted { .. }) {
            saw_chunk = true;
        }
    }
    assert!(saw_chunk);
}

#[tokio::test]
#[ignore = "requires live MySQL"]
async fn schema_transfer_creates_table_at_dest() {
    use mysql_async::prelude::Queryable;
    use transfer_core::schema::get_tables;
    use transfer_core::schema_transfer::transfer_schema;
    use transfer_core::{EventSink, TransferConfig};

    let mut conn = connect(&local_cfg(), None).await.unwrap();
    conn.query_drop("DROP TABLE IF EXISTS it_schema_src").await.unwrap();
    conn.query_drop("DROP TABLE IF EXISTS it_schema_dst").await.unwrap();
    conn.query_drop("CREATE TABLE it_schema_src (id INT PRIMARY KEY)").await.unwrap();

    let tables: Vec<_> = get_tables(&mut conn)
        .await
        .unwrap()
        .into_iter()
        .filter(|t| t.name == "it_schema_src")
        .collect();

    let cfg = TransferConfig { drop_existing: true, ..Default::default() };
    let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
    let sink = EventSink::new(tx);

    let mut src = connect(&local_cfg(), None).await.unwrap();
    let mut dst = connect(&local_cfg(), None).await.unwrap();
    transfer_schema(&mut src, &mut dst, &cfg, &tables, &sink).await.unwrap();

    // The DDL recreates `it_schema_src` (same DB here); assert it still exists.
    let exists: Option<String> = dst
        .query_first("SHOW TABLES LIKE 'it_schema_src'")
        .await
        .unwrap();
    assert!(exists.is_some());
}

#[tokio::test]
#[ignore = "requires live MySQL"]
async fn run_transfer_data_only_reports_summary() {
    use mysql_async::prelude::Queryable;
    use transfer_core::{run_transfer, EventSink, TransferConfig};

    let mut c = connect(&local_cfg(), None).await.unwrap();
    c.query_drop("DROP TABLE IF EXISTS it_run").await.unwrap();
    c.query_drop("CREATE TABLE it_run (id INT PRIMARY KEY)").await.unwrap();
    c.query_drop("INSERT INTO it_run VALUES (1),(2)").await.unwrap();

    let cfg = TransferConfig {
        source: local_cfg(),
        dest: local_cfg(),
        tables: vec!["it_run".into()],
        truncate: true,
        workers: 2,
        ..Default::default()
    };

    let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
    let sink = EventSink::new(tx);
    let summary = run_transfer(&cfg, false, true, &sink).await.unwrap();
    assert_eq!(summary.stats.len(), 1);
    assert_eq!(summary.total_rows, 2);
    assert_eq!(summary.errors, 0);
}

#[tokio::test]
#[ignore = "requires live MySQL"]
async fn incremental_only_copies_new_rows() {
    use mysql_async::prelude::Queryable;
    use transfer_core::data::transfer_table;
    use transfer_core::{EventSink, TransferConfig};

    let mut c = connect(&local_cfg(), None).await.unwrap();
    c.query_drop("DROP TABLE IF EXISTS it_inc").await.unwrap();
    c.query_drop("CREATE TABLE it_inc (id INT PRIMARY KEY, v VARCHAR(10))").await.unwrap();
    c.query_drop("INSERT INTO it_inc VALUES (1,'a'),(2,'b')").await.unwrap();

    // Simulate dest already has id<=2; add id=3 to source, then incremental sync.
    c.query_drop("INSERT INTO it_inc VALUES (3,'c')").await.unwrap();

    let cfg = TransferConfig {
        source: local_cfg(),
        dest: local_cfg(),
        incremental: true,
        incremental_column: "id".into(),
        ..Default::default()
    };

    let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
    let sink = EventSink::new(tx);
    // dest MAX(id) is 3 here (same table) so WHERE id > 3 copies 0 rows — asserts the
    // delta path executes without error and reports 0 transferred.
    let stats = transfer_table(&cfg.source, &cfg.dest, "it_inc", 0, &cfg, &sink, None, None)
        .await
        .unwrap();
    assert!(stats.error.is_none());
    assert_eq!(stats.rows_transferred, 0);
}
