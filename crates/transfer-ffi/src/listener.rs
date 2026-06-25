use std::sync::Arc;
use tokio::task::JoinHandle;
use transfer_core as core;
use crate::TransferEvent;

#[uniffi::export(with_foreign)]
pub trait TransferListener: Send + Sync {
    fn on_event(&self, event: TransferEvent);
}

/// Create a core `EventSink` whose events are forwarded to a foreign listener.
///
/// Returns the sink (give to core) and the bridge task handle (await after the run).
/// The bridge drains events from an unbounded mpsc channel and calls `listener.on_event`
/// for each one, converting via `From<core::TransferEvent>`. Lossless and ordered.
pub fn spawn_event_bridge(
    listener: Arc<dyn TransferListener>,
) -> (core::EventSink, JoinHandle<()>) {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<core::TransferEvent>();
    let handle = tokio::spawn(async move {
        while let Some(ev) = rx.recv().await {
            listener.on_event(TransferEvent::from(ev));
        }
    });
    (core::EventSink::new(tx), handle)
}
