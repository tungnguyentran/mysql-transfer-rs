import XCTest
@testable import MySQLTransfer

@MainActor
final class DiffModelTests: XCTestCase {
    func testLoadSetsErrorForUnreachableHosts() async {
        let cfg = TransferConfigModel()
        cfg.source.host = "127.0.0.1"; cfg.source.portText = "1"
        cfg.source.user = "x"; cfg.source.database = "x"
        cfg.dest = cfg.source
        let m = DiffModel(engine: EngineService())
        await m.load(config: cfg)
        XCTAssertFalse(m.loading)
        XCTAssertNotNil(m.error)
        XCTAssertNil(m.diff)
    }
}
