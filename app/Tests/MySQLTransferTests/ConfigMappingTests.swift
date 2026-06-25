import XCTest
@testable import MySQLTransfer

final class ConfigMappingTests: XCTestCase {
    func testConnectionFormMapsToFFI() {
        let m = ConnectionFormModel()
        m.host = "db.example.com"; m.portText = "3306"; m.user = "u"
        m.password = "p"; m.database = "shop"; m.charset = "utf8mb4"
        m.sshEnabled = true; m.sshHost = "bastion"; m.sshPortText = "22"
        m.sshUser = "deploy"; m.sshKeyFile = "/k.pem"
        let c = m.toFFI()
        XCTAssertEqual(c.host, "db.example.com")
        XCTAssertEqual(c.port, 3306)
        XCTAssertEqual(c.database, "shop")
        XCTAssertTrue(c.ssh.enabled)
        XCTAssertEqual(c.ssh.keyFile, "/k.pem")
        XCTAssertNil(c.ssh.password)         // empty string -> nil
    }

    func testInvalidPortFallsBackToDefault() {
        let m = ConnectionFormModel()
        m.portText = "not-a-number"
        XCTAssertEqual(m.toFFI().port, 3306) // default when unparseable
    }

    func testTransferConfigMapsOptions() {
        let t = TransferConfigModel()
        t.chunkSizeText = "5000"; t.workersText = "8"; t.dryRun = true
        t.selectedTables = ["a", "b"]
        let cfg = t.toFFI()
        XCTAssertEqual(cfg.chunkSize, 5000)
        XCTAssertEqual(cfg.workers, 8)
        XCTAssertTrue(cfg.dryRun)
        XCTAssertEqual(Set(cfg.tables), ["a", "b"])
    }
}
