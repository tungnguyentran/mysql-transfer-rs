import XCTest
@testable import MySQLTransfer

final class ConfigYamlTests: XCTestCase {
    func testSaveThenLoadRoundTrips() throws {
        let m = TransferConfigModel()
        m.source.host = "src.example.com"; m.source.portText = "3306"
        m.source.user = "su"; m.source.password = "sp"; m.source.database = "shop"
        m.source.sshEnabled = true; m.source.sshHost = "bastion"; m.source.sshKeyFile = "/k.pem"
        m.dest.host = "dst.example.com"; m.dest.user = "du"; m.dest.database = "shop2"
        m.chunkSizeText = "5000"; m.workersText = "8"; m.dropExisting = true
        m.includeViews = true; m.incremental = true; m.incrementalColumn = "updated_at"

        let url = URL(fileURLWithPath: NSTemporaryDirectory())
            .appendingPathComponent("cfg-\(UUID()).yaml")
        try ConfigYaml.save(m, to: url)

        let loaded = TransferConfigModel()
        try ConfigYaml.load(url, into: loaded)
        XCTAssertEqual(loaded.source.host, "src.example.com")
        XCTAssertTrue(loaded.source.sshEnabled)
        XCTAssertEqual(loaded.source.sshKeyFile, "/k.pem")
        XCTAssertEqual(loaded.dest.database, "shop2")
        XCTAssertEqual(loaded.chunkSizeText, "5000")
        XCTAssertEqual(loaded.workersText, "8")
        XCTAssertTrue(loaded.dropExisting)
        XCTAssertTrue(loaded.includeViews)
        XCTAssertTrue(loaded.incremental)
        XCTAssertEqual(loaded.incrementalColumn, "updated_at")
    }

    func testLoadReadsCliStyleConfig() throws {
        let yaml = """
        source:
          host: db
          port: 3306
          user: u
          password: p
          database: d
          charset: utf8mb4
        destination:
          host: db2
          port: 3306
          user: u2
          password: p2
          database: d2
        options:
          chunk_size: 2000
          workers: 2
          include_triggers: true
        """
        let url = URL(fileURLWithPath: NSTemporaryDirectory())
            .appendingPathComponent("cli-\(UUID()).yaml")
        try yaml.write(to: url, atomically: true, encoding: .utf8)
        let m = TransferConfigModel()
        try ConfigYaml.load(url, into: m)
        XCTAssertEqual(m.source.host, "db")
        XCTAssertEqual(m.dest.host, "db2")
        XCTAssertEqual(m.chunkSizeText, "2000")
        XCTAssertEqual(m.workersText, "2")
        XCTAssertTrue(m.includeTriggers)
    }
}
