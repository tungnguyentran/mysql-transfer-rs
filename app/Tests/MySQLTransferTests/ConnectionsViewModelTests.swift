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
        XCTAssertNotNil(vm.sourceStatus)
        XCTAssertFalse(vm.testing)
    }
}
