import Foundation

/// Implements the UniFFI foreign callback. UniFFI invokes `onEvent` on a worker
/// thread, so every call hops to the main actor before touching UI state.
final class ListenerBridge: TransferListener {
    private let model: TransferProgressModel
    init(model: TransferProgressModel) { self.model = model }

    func onEvent(event: TransferEvent) {
        Task { @MainActor in
            model.apply(event)
        }
    }
}
