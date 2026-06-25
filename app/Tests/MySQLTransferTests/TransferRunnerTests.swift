import XCTest
@testable import MySQLTransfer

@MainActor
final class TransferRunnerTests: XCTestCase {
    func testRunCapturesErrorForUnreachableHost() async {
        let cfg = TransferConfigModel()
        cfg.source.host = "127.0.0.1"; cfg.source.portText = "1"
        cfg.source.user = "x"; cfg.source.database = "x"
        cfg.dest = cfg.source
        let runner = TransferRunner(engine: EngineService())
        await runner.run(config: cfg, schema: true, data: true)
        XCTAssertFalse(runner.progress.running)
        XCTAssertNotNil(runner.runError)
    }
}
