import Foundation

@Observable
final class TransferConfigModel {
    var source = ConnectionFormModel()
    var dest = ConnectionFormModel()

    var chunkSizeText = "10000"
    var workersText = "4"
    var dropExisting = false
    var truncate = false
    var incremental = false
    var incrementalColumn = ""
    var includeViews = false
    var includeRoutines = false
    var includeTriggers = false
    var dryRun = false

    var selectedTables: Set<String> = []
    var excludeTables: [String] = []

    func toFFI() -> TransferConfig {
        TransferConfig(
            source: source.toFFI(),
            dest: dest.toFFI(),
            tables: Array(selectedTables).sorted(),
            excludeTables: excludeTables,
            chunkSize: UInt32(chunkSizeText) ?? 10000,
            workers: UInt32(workersText) ?? 4,
            dropExisting: dropExisting,
            truncate: truncate,
            incremental: incremental,
            incrementalColumn: incrementalColumn,
            includeViews: includeViews,
            includeRoutines: includeRoutines,
            includeTriggers: includeTriggers,
            dryRun: dryRun
        )
    }
}
