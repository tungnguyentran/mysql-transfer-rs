import Foundation

struct TableProgress {
    var total: UInt64 = 0
    var done: UInt64 = 0
    var finished = false
    var error: String?
    var fraction: Double { total == 0 ? (finished ? 1 : 0) : min(1, Double(done) / Double(total)) }
}

@Observable
@MainActor
final class TransferProgressModel {
    var perTable: [String: TableProgress] = [:]
    var orderedTables: [String] = []
    var logLines: [String] = []
    var summary: TransferSummary?
    var running = false

    func reset() {
        perTable = [:]; orderedTables = []; logLines = []; summary = nil; running = false
    }

    private func ensure(_ table: String) {
        if perTable[table] == nil { perTable[table] = TableProgress(); orderedTables.append(table) }
    }

    func apply(_ event: TransferEvent) {
        switch event {
        case .phase(let name):
            logLines.append("— \(name) —")
        case .tableCounted(let table, let rows):
            ensure(table); perTable[table]?.total = rows
        case .tableStarted(let table, let totalRows):
            ensure(table); perTable[table]?.total = totalRows
        case .chunkInserted(let table, let rows):
            ensure(table); perTable[table]?.done += rows
        case .tableCompleted(let stats):
            ensure(stats.table)
            perTable[stats.table]?.finished = true
            perTable[stats.table]?.error = stats.error
            if perTable[stats.table]?.total == 0 {
                perTable[stats.table]?.total = stats.rowsTransferred
            }
            // Reconcile `done` with the authoritative final count from stats, so a
            // successful table reaches its true transferred count even if fewer
            // chunkInserted events were observed than rows actually transferred.
            if let done = perTable[stats.table]?.done, done < stats.rowsTransferred {
                perTable[stats.table]?.done = stats.rowsTransferred
            }
        case .log(let level, let message):
            logLines.append("[\(level)] \(message)")
        case .summary(let summary):
            self.summary = summary
        }
    }
}
