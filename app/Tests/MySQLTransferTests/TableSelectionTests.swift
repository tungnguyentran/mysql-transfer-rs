import XCTest
@testable import MySQLTransfer

final class TableSelectionTests: XCTestCase {
    func testToggleSelectionUpdatesConfig() {
        let config = TransferConfigModel()
        let helper = TableSelectionHelper(config: config)
        helper.toggle("users")
        helper.toggle("orders")
        XCTAssertEqual(config.selectedTables, ["users", "orders"])
        helper.toggle("users")
        XCTAssertEqual(config.selectedTables, ["orders"])
        helper.selectAll(["a", "b", "c"])
        XCTAssertEqual(config.selectedTables, ["a", "b", "c"])
        helper.selectNone()
        XCTAssertTrue(config.selectedTables.isEmpty)
    }
}
