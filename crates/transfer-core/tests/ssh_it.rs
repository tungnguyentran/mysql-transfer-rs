//! SSH tunnel tests. Require a reachable SSH server that can forward to MySQL.
//! Run with: cargo test -p transfer-core --test ssh_it -- --ignored

use transfer_core::ssh_tunnel::{open_tunnel, Tunnel};
use transfer_core::{ConnectionConfig, SshConfig};

#[tokio::test]
async fn open_tunnel_returns_none_when_disabled() {
    let cfg = ConnectionConfig::default(); // ssh disabled
    let t = open_tunnel(&cfg).await.unwrap();
    assert!(t.is_none());
}

#[tokio::test]
#[ignore = "requires live SSH + MySQL"]
async fn tunnel_forwards_to_remote_mysql() {
    let ssh = SshConfig {
        enabled: true,
        host: std::env::var("IT_SSH_HOST").unwrap(),
        port: 22,
        user: std::env::var("IT_SSH_USER").unwrap(),
        password: std::env::var("IT_SSH_PASS").ok(),
        key_file: std::env::var("IT_SSH_KEY").ok(),
        key_password: None,
    };
    let tunnel = Tunnel::open(&ssh, "127.0.0.1", 3306).await.unwrap();
    let (host, port) = tunnel.local_addr();
    assert_eq!(host, "127.0.0.1");
    assert!(port > 0);
    // A TCP connect to the local end should succeed (forwarded to remote MySQL).
    let stream = tokio::net::TcpStream::connect((host.as_str(), port)).await;
    assert!(stream.is_ok());
}
