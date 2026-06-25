//! UniFFI binding layer over `transfer-core`.

uniffi::setup_scaffolding!();

mod types;
pub use types::*;

mod listener;
pub use listener::*;

use std::sync::Arc;
use transfer_core as core;

#[uniffi::export]
pub fn test_connection(cfg: ConnectionConfig) -> ConnectionTestResult {
    let core_cfg: core::ConnectionConfig = cfg.into();
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    let (success, message) = rt.block_on(core::test_connection(&core_cfg));
    ConnectionTestResult { success, message }
}

#[uniffi::export(async_runtime = "tokio")]
pub async fn run_transfer(
    cfg: TransferConfig,
    schema: bool,
    data: bool,
    listener: Arc<dyn TransferListener>,
) -> Result<TransferSummary, TransferError> {
    let core_cfg: core::TransferConfig = cfg.into();
    let (sink, bridge) = spawn_event_bridge(listener);
    let result = core::run_transfer(&core_cfg, schema, data, &sink).await;
    drop(sink);            // close channel so the bridge drains and exits
    let _ = bridge.await;  // ensure all events delivered before returning
    result.map(Into::into).map_err(Into::into)
}

#[uniffi::export(async_runtime = "tokio")]
pub async fn run_inspect(cfg: TransferConfig) -> Result<Inspection, TransferError> {
    let core_cfg: core::TransferConfig = cfg.into();
    core::run_inspect(&core_cfg).await.map(Into::into).map_err(Into::into)
}

#[uniffi::export(async_runtime = "tokio")]
pub async fn run_diff(cfg: TransferConfig) -> Result<SchemaDiff, TransferError> {
    let core_cfg: core::TransferConfig = cfg.into();
    core::run_diff(&core_cfg).await.map(Into::into).map_err(Into::into)
}
