//! Core error type. The library never prints or exits — it returns these.

#[derive(Debug, thiserror::Error)]
pub enum TransferError {
    #[error("config error: {0}")]
    Config(String),
    #[error("ssh error: {0}")]
    Ssh(String),
    #[error("mysql error: {0}")]
    MySql(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

impl From<mysql_async::Error> for TransferError {
    fn from(e: mysql_async::Error) -> Self {
        TransferError::MySql(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, TransferError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_includes_variant_context() {
        let e = TransferError::Config("bad".into());
        assert_eq!(e.to_string(), "config error: bad");
    }

    #[test]
    fn io_error_converts() {
        let io = std::io::Error::new(std::io::ErrorKind::NotFound, "nope");
        let e: TransferError = io.into();
        assert!(matches!(e, TransferError::Io(_)));
    }
}
