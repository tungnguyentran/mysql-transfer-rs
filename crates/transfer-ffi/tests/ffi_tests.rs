use transfer_ffi::{ConnectionConfig, SshConfig};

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
