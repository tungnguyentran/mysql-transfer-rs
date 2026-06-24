//! Progress event model emitted by the core (the UI-agnostic seam).

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Level {
    Info,
    Warn,
    DryRun,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableStats {
    pub table: String,
    pub rows_transferred: u64,
    pub chunks: u64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TransferSummary {
    pub stats: Vec<TableStats>,
    pub total_rows: u64,
    pub errors: u64,
    pub elapsed_secs: f64,
    pub rows_per_sec: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TransferEvent {
    Phase(String),
    TableCounted { table: String, rows: u64 },
    TableStarted { table: String, total_rows: u64 },
    ChunkInserted { table: String, rows: u64 },
    TableCompleted(TableStats),
    Log { level: Level, message: String },
    Summary(TransferSummary),
}

/// Cloneable handle the core uses to publish progress events.
#[derive(Clone)]
pub struct EventSink {
    tx: tokio::sync::mpsc::UnboundedSender<TransferEvent>,
}

impl EventSink {
    pub fn new(tx: tokio::sync::mpsc::UnboundedSender<TransferEvent>) -> Self {
        Self { tx }
    }

    pub fn send(&self, ev: TransferEvent) {
        // Ignore send errors: a dropped receiver just means nobody is rendering.
        let _ = self.tx.send(ev);
    }

    pub fn log(&self, level: Level, message: impl Into<String>) {
        self.send(TransferEvent::Log {
            level,
            message: message.into(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn sink_forwards_events_to_receiver() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let sink = EventSink::new(tx);
        sink.send(TransferEvent::Phase("Data".into()));
        sink.log(Level::Info, "hello");

        assert_eq!(rx.recv().await.unwrap(), TransferEvent::Phase("Data".into()));
        assert_eq!(
            rx.recv().await.unwrap(),
            TransferEvent::Log { level: Level::Info, message: "hello".into() }
        );
    }

    #[test]
    fn sink_send_after_receiver_dropped_is_silent() {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        drop(rx);
        let sink = EventSink::new(tx);
        sink.send(TransferEvent::Phase("x".into())); // must not panic
    }
}
