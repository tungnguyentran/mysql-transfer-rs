import XCTest
@testable import MySQLTransfer

final class EngineServiceTests: XCTestCase {
    func testTestConnectionFailsForUnreachableHost() async {
        let svc = EngineService()
        let cfg = ConnectionConfig(host: "127.0.0.1", port: 1, user: "x", password: "x",
                                   database: "x", charset: "utf8mb4",
                                   ssh: SshConfig(enabled: false, host: "", port: 22, user: "",
                                                  password: nil, keyFile: nil, keyPassword: nil))
        let r = await svc.test(cfg)
        XCTAssertFalse(r.success)
        XCTAssertFalse(r.message.isEmpty)
    }
}
