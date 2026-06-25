use std::sync::{Arc, Mutex};
use transfer_ffi::{ConnectionConfig, SshConfig, TransferEvent, TransferListener};

struct Collector(Arc<Mutex<Vec<String>>>);
impl TransferListener for Collector {
    fn on_event(&self, event: TransferEvent) {
        if let TransferEvent::Phase { name } = event {
            self.0.lock().unwrap().push(name);
        }
    }
}

#[tokio::test]
async fn bridge_forwards_core_events_to_listener() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let listener: Arc<dyn TransferListener> = Arc::new(Collector(seen.clone()));
    let (sink, handle) = transfer_ffi::spawn_event_bridge(listener);
    sink.send(transfer_core::TransferEvent::Phase("Connecting".into()));
    drop(sink); // close channel so the bridge task ends
    handle.await.unwrap();
    assert_eq!(seen.lock().unwrap().as_slice(), &["Connecting".to_string()]);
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
