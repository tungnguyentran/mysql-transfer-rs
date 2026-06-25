import Foundation

/// Thin wrapper over the UniFFI-generated free functions. The FFI functions are
/// async and run on the crate's bundled tokio runtime, so calls do not block the
/// Swift main thread. Callbacks (TransferListener) arrive on a worker thread.
final class EngineService {
    /// Runs the synchronous FFI `testConnection` off the main actor via a
    /// detached Task so the UI stays responsive while the TCP handshake
    /// and MySQL auth are in flight.
    func test(_ cfg: ConnectionConfig) async -> ConnectionTestResult {
        await Task.detached(priority: .userInitiated) {
            testConnection(cfg: cfg)
        }.value
    }

    func inspect(_ cfg: TransferConfig) async throws -> Inspection {
        try await runInspect(cfg: cfg)
    }

    func diff(_ cfg: TransferConfig) async throws -> SchemaDiff {
        try await runDiff(cfg: cfg)
    }

    func transfer(_ cfg: TransferConfig, schema: Bool, data: Bool,
                  listener: TransferListener) async throws -> TransferSummary {
        try await runTransfer(cfg: cfg, schema: schema, data: data, listener: listener)
    }
}
