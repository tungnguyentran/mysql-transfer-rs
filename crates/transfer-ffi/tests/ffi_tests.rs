use std::sync::{Arc, Mutex};
use transfer_ffi::{ConnectionConfig, SshConfig, TransferEvent, TransferListener};

struct Collector(Arc<Mutex<Vec<TransferEvent>>>);
impl TransferListener for Collector {
    fn on_event(&self, event: TransferEvent) {
        self.0.lock().unwrap().push(event);
    }
}

#[tokio::test]
async fn bridge_forwards_core_events_to_listener() {
    let seen: Arc<Mutex<Vec<TransferEvent>>> = Arc::new(Mutex::new(Vec::new()));
    let listener: Arc<dyn TransferListener> = Arc::new(Collector(seen.clone()));
    let (sink, handle) = transfer_ffi::spawn_event_bridge(listener);

    // Push 3 distinct core event types through the sink.
    sink.send(transfer_core::TransferEvent::Phase("Connecting".into()));
    sink.send(transfer_core::TransferEvent::Log {
        level: transfer_core::Level::Info,
        message: "hello".into(),
    });
    sink.send(transfer_core::TransferEvent::TableCounted {
        table: "t".into(),
        rows: 42,
    });

    drop(sink); // close channel so the bridge task ends
    handle.await.unwrap();

    let events = seen.lock().unwrap();
    assert_eq!(events.len(), 3, "expected exactly 3 events in order");

    // Assert first event: Phase with correct name
    match &events[0] {
        TransferEvent::Phase { name } => assert_eq!(name, "Connecting"),
        _ => panic!("event[0]: expected Phase {{ name: \"Connecting\" }}"),
    }

    // Assert second event: Log with correct message
    match &events[1] {
        TransferEvent::Log { message, .. } => assert_eq!(message, "hello"),
        _ => panic!("event[1]: expected Log {{ message: \"hello\" }}"),
    }

    // Assert third event: TableCounted with correct table and rows
    match &events[2] {
        TransferEvent::TableCounted { table, rows } => {
            assert_eq!(table, "t");
            assert_eq!(*rows, 42);
        }
        _ => panic!("event[2]: expected TableCounted {{ table: \"t\", rows: 42 }}"),
    }
}

#[test]
fn test_connection_returns_result_for_bad_host() {
    let cfg = transfer_ffi::ConnectionConfig {
        host: "127.0.0.1".into(), port: 1, user: "x".into(), password: "x".into(),
        database: "x".into(), charset: "utf8mb4".into(),
        ssh: transfer_ffi::SshConfig { enabled: false, host: "".into(), port: 22,
            user: "".into(), password: None, key_file: None, key_password: None },
    };
    let r = transfer_ffi::test_connection(cfg);
    assert!(!r.success);
    assert!(!r.message.is_empty());
}

#[tokio::test]
async fn run_inspect_errors_cleanly_on_unreachable_host() {
    let conn = transfer_ffi::ConnectionConfig {
        host: "127.0.0.1".into(), port: 1, user: "x".into(), password: "x".into(),
        database: "x".into(), charset: "utf8mb4".into(),
        ssh: transfer_ffi::SshConfig { enabled: false, host: "".into(), port: 22,
            user: "".into(), password: None, key_file: None, key_password: None },
    };
    let cfg = transfer_ffi::TransferConfig {
        source: conn.clone(), dest: conn, tables: vec![], exclude_tables: vec![],
        chunk_size: 10000, workers: 4, drop_existing: false, truncate: false,
        incremental: false, incremental_column: "".into(), include_views: false,
        include_routines: false, include_triggers: false, dry_run: false,
    };
    let err = transfer_ffi::run_inspect(cfg).await.unwrap_err();
    assert!(
        matches!(
            err,
            transfer_ffi::TransferError::MySql(_) | transfer_ffi::TransferError::Io(_)
        ),
        "expected a MySql or Io error from an unreachable host"
    );
}

#[test]
fn config_roundtrips_to_core_and_back() {
    let ffi = ConnectionConfig {
        host: "db".into(), port: 3306, user: "u".into(), password: "p".into(),
        database: "d".into(), charset: "utf8mb4".into(),
        ssh: SshConfig { enabled: false, host: "".into(), port: 22, user: "".into(),
                         password: None, key_file: None, key_password: None },
    };
    let core: transfer_core::ConnectionConfig = ffi.clone().into();
    let back: ConnectionConfig = core.into();
    assert_eq!(back.host, "db");
    assert_eq!(back.port, 3306);
    assert!(!back.ssh.enabled);
}
