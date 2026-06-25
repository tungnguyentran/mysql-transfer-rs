import Foundation

@Observable
@MainActor
final class DiffModel {
    private let engine: EngineService
    var diff: SchemaDiff?
    var loading = false
    var error: String?

    init(engine: EngineService) { self.engine = engine }

    func load(config: TransferConfigModel) async {
        loading = true; error = nil
        defer { loading = false }
        do { diff = try await engine.diff(config.toFFI()) }
        catch { self.error = String(describing: error); diff = nil }
    }
}
