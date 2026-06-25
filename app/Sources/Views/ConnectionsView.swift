import SwiftUI

enum TestStatus {
    case idle
    case testing
    case success(String)
    case failure(String)
}

@Observable
@MainActor
final class ConnectionsViewModel {
    var config: TransferConfigModel
    private let engine: EngineService
    var sourceStatus: TestStatus = .idle
    var destStatus: TestStatus = .idle

    var testing: Bool {
        if case .testing = sourceStatus { return true }
        if case .testing = destStatus { return true }
        return false
    }

    init(config: TransferConfigModel, engine: EngineService) {
        self.config = config
        self.engine = engine
    }

    func testSource() async { await test(config.source) { self.sourceStatus = $0 } }
    func testDest() async { await test(config.dest) { self.destStatus = $0 } }

    private func test(_ form: ConnectionFormModel, set: @escaping (TestStatus) -> Void) async {
        set(.testing)
        let result = await engine.test(form.toFFI())
        set(result.success ? .success(result.message) : .failure(result.message))
    }
}

struct ConnectionsView: View {
    @State private var vm: ConnectionsViewModel

    init(config: TransferConfigModel, engine: EngineService) {
        _vm = State(initialValue: ConnectionsViewModel(config: config, engine: engine))
    }

    var body: some View {
        Form {
            connectionSection("Source", form: vm.config.source,
                              status: vm.sourceStatus) { await vm.testSource() }
            connectionSection("Destination", form: vm.config.dest,
                              status: vm.destStatus) { await vm.testDest() }
        }
        .formStyle(.grouped)
        .navigationTitle("Connections")
    }

    @ViewBuilder
    private func connectionSection(_ title: String, form: ConnectionFormModel,
                                   status: TestStatus, test: @escaping () async -> Void) -> some View {
        @Bindable var form = form
        let isTesting: Bool = {
            if case .testing = status { return true }
            return false
        }()
        Section(title) {
            TextField("Host", text: $form.host)
            TextField("Port", text: $form.portText)
            TextField("User", text: $form.user)
            SecureField("Password", text: $form.password)
            TextField("Database", text: $form.database)
            TextField("Charset", text: $form.charset)
            Toggle("Use SSH tunnel", isOn: $form.sshEnabled)
            if form.sshEnabled {
                TextField("SSH Host", text: $form.sshHost)
                TextField("SSH Port", text: $form.sshPortText)
                TextField("SSH User", text: $form.sshUser)
                SecureField("SSH Password", text: $form.sshPassword)
                TextField("SSH Key File", text: $form.sshKeyFile)
            }
            HStack {
                Button("Test Connection") { Task { await test() } }
                    .disabled(isTesting)
                if isTesting {
                    ProgressView().controlSize(.small)
                }
                statusView(for: status)
            }
        }
    }

    @ViewBuilder
    private func statusView(for status: TestStatus) -> some View {
        switch status {
        case .idle, .testing:
            EmptyView()
        case .success(let msg):
            Text(msg)
                .font(.callout)
                .foregroundStyle(.green)
        case .failure(let msg):
            Text(msg)
                .font(.callout)
                .foregroundStyle(.red)
        }
    }
}
