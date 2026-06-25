//! UniFFI binding layer over `transfer-core`.

uniffi::setup_scaffolding!();

mod types;
pub use types::*;

mod listener;
pub use listener::*;

use transfer_core as core;

#[uniffi::export]
pub fn test_connection(cfg: ConnectionConfig) -> ConnectionTestResult {
    let core_cfg: core::ConnectionConfig = cfg.into();
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    let (success, message) = rt.block_on(core::test_connection(&core_cfg));
    ConnectionTestResult { success, message }
}
