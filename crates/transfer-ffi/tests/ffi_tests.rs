use transfer_ffi::{ConnectionConfig, SshConfig};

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
