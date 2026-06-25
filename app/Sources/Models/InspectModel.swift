import Foundation

@Observable
@MainActor
final class InspectModel {
    private let engine: EngineService
    var tables: [TableInfo] = []
    var loading = false
    var error: String?

    init(engine: EngineService) { self.engine = engine }

    func load(config: TransferConfigModel) async {
        loading = true
        error = nil
        defer { loading = false }
        do {
            let inspection = try await engine.inspect(config.toFFI())
            tables = inspection.tables
        } catch {
            self.error = String(describing: error)
            tables = []
        }
    }
}
