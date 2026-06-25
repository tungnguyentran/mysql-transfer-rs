import XCTest
@testable import MySQLTransfer

final class OptionsBindingTests: XCTestCase {
    func testOptionsFlowIntoFFIConfig() {
        let m = TransferConfigModel()
        m.chunkSizeText = "2500"; m.workersText = "6"
        m.dropExisting = true; m.incremental = true; m.incrementalColumn = "updated_at"
        m.includeViews = true; m.includeRoutines = true; m.includeTriggers = true
        let cfg = m.toFFI()
        XCTAssertEqual(cfg.chunkSize, 2500)
        XCTAssertEqual(cfg.workers, 6)
        XCTAssertTrue(cfg.dropExisting)
        XCTAssertTrue(cfg.incremental)
        XCTAssertEqual(cfg.incrementalColumn, "updated_at")
        XCTAssertTrue(cfg.includeViews && cfg.includeRoutines && cfg.includeTriggers)
    }
}
