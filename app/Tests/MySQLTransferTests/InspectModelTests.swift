import XCTest
@testable import MySQLTransfer

@MainActor
final class InspectModelTests: XCTestCase {
    func testLoadSetsErrorForUnreachableSource() async {
        let cfg = TransferConfigModel()
        cfg.source.host = "127.0.0.1"; cfg.source.portText = "1"
        cfg.source.user = "x"; cfg.source.database = "x"
        let m = InspectModel(engine: EngineService())
        await m.load(config: cfg)
        XCTAssertFalse(m.loading)
        XCTAssertNotNil(m.error)
        XCTAssertTrue(m.tables.isEmpty)
    }
}
