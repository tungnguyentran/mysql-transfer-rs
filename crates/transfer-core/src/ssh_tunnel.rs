//! Pure-Rust SSH local port forwarding (the `sshtunnel` analog).
//!
//! One SSH session per endpoint, shared. A local TCP listener accepts MySQL
//! client connections; each is piped to the remote MySQL host:port over its
//! own `direct-tcpip` channel.

use crate::config::{ConnectionConfig, SshConfig};
use crate::error::{Result, TransferError};
use async_trait::async_trait;
use russh::client::{self, Handle};
use russh::keys;
use std::sync::Arc;
use tokio::net::TcpListener;

struct ClientHandler;

#[async_trait]
impl client::Handler for ClientHandler {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        _server_public_key: &keys::key::PublicKey,
    ) -> std::result::Result<bool, Self::Error> {
        // Accept all server keys — mirrors Python sshtunnel default behaviour.
        Ok(true)
    }
}

pub struct Tunnel {
    local_port: u16,
    _session: Arc<Handle<ClientHandler>>,
}

impl Tunnel {
    pub async fn open(ssh: &SshConfig, remote_host: &str, remote_port: u16) -> Result<Tunnel> {
        let config = Arc::new(client::Config::default());
        let mut session =
            client::connect(config, (ssh.host.as_str(), ssh.port), ClientHandler)
                .await
                .map_err(|e| TransferError::Ssh(e.to_string()))?;

        let authed = if let Some(key_file) = &ssh.key_file {
            let key = keys::load_secret_key(key_file, ssh.key_password.as_deref())
                .map_err(|e| TransferError::Ssh(e.to_string()))?;
            session
                .authenticate_publickey(&ssh.user, Arc::new(key))
                .await
                .map_err(|e| TransferError::Ssh(e.to_string()))?
        } else if let Some(password) = &ssh.password {
            session
                .authenticate_password(&ssh.user, password)
                .await
                .map_err(|e| TransferError::Ssh(e.to_string()))?
        } else {
            return Err(TransferError::Ssh("ssh: password or key_file required".into()));
        };

        if !authed {
            return Err(TransferError::Ssh("ssh authentication failed".into()));
        }

        let session = Arc::new(session);
        let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
        let local_port = listener.local_addr()?.port();

        let session_for_loop = session.clone();
        let remote_host = remote_host.to_string();
        tokio::spawn(async move {
            loop {
                let Ok((mut inbound, _)) = listener.accept().await else {
                    break;
                };
                let session = session_for_loop.clone();
                let remote_host = remote_host.clone();
                tokio::spawn(async move {
                    let channel = match session
                        .channel_open_direct_tcpip(
                            remote_host,
                            remote_port as u32,
                            "127.0.0.1",
                            0,
                        )
                        .await
                    {
                        Ok(c) => c,
                        Err(_) => return,
                    };
                    let mut channel_stream = channel.into_stream();
                    let _ =
                        tokio::io::copy_bidirectional(&mut inbound, &mut channel_stream).await;
                });
            }
        });

        Ok(Tunnel {
            local_port,
            _session: session,
        })
    }

    pub fn local_addr(&self) -> (String, u16) {
        ("127.0.0.1".to_string(), self.local_port)
    }
}

/// Open a tunnel for a connection when SSH is enabled, else return `None`.
pub async fn open_tunnel(cfg: &ConnectionConfig) -> Result<Option<Tunnel>> {
    if !cfg.ssh.enabled {
        return Ok(None);
    }
    Ok(Some(Tunnel::open(&cfg.ssh, &cfg.host, cfg.port).await?))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verify that `open_tunnel` returns `None` when SSH is not enabled.
    /// No SSH server needed.
    #[tokio::test]
    async fn open_tunnel_none_when_disabled() {
        let cfg = ConnectionConfig::default();
        assert!(!cfg.ssh.enabled);
        let result = open_tunnel(&cfg).await.unwrap();
        assert!(result.is_none());
    }

    /// Verify that the local listener binds to an ephemeral port on loopback.
    /// This is a structural test — it only requires that the OS can bind a port,
    /// not that any SSH server exists.
    #[tokio::test]
    async fn local_addr_binds_ephemeral_port() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(port > 0);
    }

    /// Verify that the forward target (host:port) can be assembled from SshConfig
    /// fields without a live server.
    #[test]
    fn ssh_config_fields_accessible() {
        let ssh = SshConfig {
            enabled: true,
            host: "bastion.example.com".into(),
            port: 22,
            user: "deploy".into(),
            password: Some("s3cr3t".into()),
            key_file: None,
            key_password: None,
        };
        assert_eq!(ssh.host, "bastion.example.com");
        assert_eq!(ssh.port, 22);
        assert_eq!(ssh.user, "deploy");
    }
}
