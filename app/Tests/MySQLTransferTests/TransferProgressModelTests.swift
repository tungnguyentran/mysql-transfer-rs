import XCTest
@testable import MySQLTransfer

@MainActor
final class TransferProgressModelTests: XCTestCase {
    func testEventsReduceIntoProgress() {
        let m = TransferProgressModel()
        m.apply(.phase(name: "Data"))
        m.apply(.tableStarted(table: "users", totalRows: 100))
        m.apply(.chunkInserted(table: "users", rows: 40))
        m.apply(.chunkInserted(table: "users", rows: 60))
        m.apply(.tableCompleted(stats: TableStats(table: "users", rowsTransferred: 100,
                                                  chunks: 2, error: nil)))
        XCTAssertEqual(m.perTable["users"]?.total, 100)
        XCTAssertEqual(m.perTable["users"]?.done, 100)
        XCTAssertTrue(m.perTable["users"]?.finished ?? false)
        XCTAssertEqual(m.orderedTables, ["users"])

        m.apply(.log(level: .warn, message: "retrying"))
        XCTAssertTrue(m.logLines.contains { $0.contains("retrying") })

        let summary = TransferSummary(stats: [], totalRows: 100, errors: 0,
                                      elapsedSecs: 1.0, rowsPerSec: 100)
        m.apply(.summary(summary: summary))
        XCTAssertEqual(m.summary?.totalRows, 100)
    }

    func testTableCountedSetsTotal() {
        let m = TransferProgressModel()
        m.apply(.tableCounted(table: "orders", rows: 500))
        XCTAssertEqual(m.perTable["orders"]?.total, 500)
        XCTAssertEqual(m.perTable["orders"]?.done, 0)
        XCTAssertFalse(m.perTable["orders"]?.finished ?? true)
        XCTAssertEqual(m.orderedTables, ["orders"])
    }

    func testChunkInsertedAccumulates() {
        let m = TransferProgressModel()
        m.apply(.tableStarted(table: "products", totalRows: 1000))
        m.apply(.chunkInserted(table: "products", rows: 200))
        m.apply(.chunkInserted(table: "products", rows: 300))
        XCTAssertEqual(m.perTable["products"]?.done, 500)
        XCTAssertEqual(m.perTable["products"]?.total, 1000)
    }

    func testTableCompletedWithError() {
        let m = TransferProgressModel()
        m.apply(.tableStarted(table: "logs", totalRows: 50))
        m.apply(.tableCompleted(stats: TableStats(table: "logs", rowsTransferred: 25,
                                                  chunks: 1, error: "connection lost")))
        XCTAssertTrue(m.perTable["logs"]?.finished ?? false)
        XCTAssertEqual(m.perTable["logs"]?.error, "connection lost")
    }

    func testPhaseAppendsToLog() {
        let m = TransferProgressModel()
        m.apply(.phase(name: "Schema"))
        m.apply(.phase(name: "Data"))
        XCTAssertTrue(m.logLines.contains { $0.contains("Schema") })
        XCTAssertTrue(m.logLines.contains { $0.contains("Data") })
    }

    func testSummaryIsStored() {
        let m = TransferProgressModel()
        let summary = TransferSummary(stats: [], totalRows: 999, errors: 2,
                                      elapsedSecs: 5.0, rowsPerSec: 200)
        m.apply(.summary(summary: summary))
        XCTAssertEqual(m.summary?.totalRows, 999)
        XCTAssertEqual(m.summary?.errors, 2)
    }

    func testTableCompletedWithZeroTotalFallsBackToStats() {
        let m = TransferProgressModel()
        // No tableStarted — total is 0
        m.apply(.tableCompleted(stats: TableStats(table: "audit", rowsTransferred: 77,
                                                  chunks: 1, error: nil)))
        XCTAssertEqual(m.perTable["audit"]?.total, 77)
        XCTAssertEqual(m.perTable["audit"]?.done, 77)
        XCTAssertTrue(m.perTable["audit"]?.finished ?? false)
    }

    func testResetClearsState() {
        let m = TransferProgressModel()
        m.apply(.tableStarted(table: "t1", totalRows: 10))
        m.apply(.phase(name: "X"))
        let summary = TransferSummary(stats: [], totalRows: 10, errors: 0, elapsedSecs: 1, rowsPerSec: 10)
        m.apply(.summary(summary: summary))
        m.reset()
        XCTAssertTrue(m.perTable.isEmpty)
        XCTAssertTrue(m.orderedTables.isEmpty)
        XCTAssertTrue(m.logLines.isEmpty)
        XCTAssertNil(m.summary)
    }

    func testOrderedTablesPreservesInsertionOrder() {
        let m = TransferProgressModel()
        m.apply(.tableStarted(table: "c", totalRows: 1))
        m.apply(.tableStarted(table: "a", totalRows: 1))
        m.apply(.tableStarted(table: "b", totalRows: 1))
        XCTAssertEqual(m.orderedTables, ["c", "a", "b"])
    }
}
