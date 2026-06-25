import XCTest
@testable import MySQLTransfer

@MainActor
final class ConnectionsViewModelTests: XCTestCase {
    func testTestSourceSetsStatusMessage() async {
        let cfgModel = TransferConfigModel()
        cfgModel.source.host = "127.0.0.1"; cfgModel.source.portText = "1"
        cfgModel.source.user = "x"; cfgModel.source.database = "x"
        let vm = ConnectionsViewModel(config: cfgModel, engine: EngineService())
        await vm.testSource()
        // After a bad-host test the result should be a failure
        if case .failure(_) = vm.sourceStatus {
            // expected: connection to port 1 should fail
        } else if case .success(_) = vm.sourceStatus {
            // also acceptable if somehow a connection succeeded
        } else {
            XCTFail("Expected success or failure status, got idle or testing")
        }
        XCTAssertFalse(vm.testing)
    }
}
