import SwiftUI

@Observable
@MainActor
final class ConnectionsViewModel {
    var config: TransferConfigModel
    private let engine: EngineService
    var sourceStatus: String?
    var destStatus: String?
    var testing = false

    init(config: TransferConfigModel, engine: EngineService) {
        self.config = config
        self.engine = engine
    }

    func testSource() async { await test(config.source) { self.sourceStatus = $0 } }
    func testDest() async { await test(config.dest) { self.destStatus = $0 } }

    private func test(_ form: ConnectionFormModel, set: @escaping (String) -> Void) async {
        testing = true
        defer { testing = false }
        let result = await engine.test(form.toFFI())
        set((result.success ? "✓ " : "✗ ") + result.message)
    }
}

struct ConnectionsView: View {
    @Bindable var vm: ConnectionsViewModel

    var body: some View {
        Form {
            connectionSection("Source", form: vm.config.source,
                              status: vm.sourceStatus) { await vm.testSource() }
            connectionSection("Destination", form: vm.config.dest,
                              status: vm.destStatus) { await vm.testDest() }
        }
        .formStyle(.grouped)
        .disabled(vm.testing)
        .navigationTitle("Connections")
    }

    @ViewBuilder
    private func connectionSection(_ title: String, form: ConnectionFormModel,
                                   status: String?, test: @escaping () async -> Void) -> some View {
        @Bindable var form = form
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
                if let status { Text(status).font(.callout).foregroundStyle(.secondary) }
            }
        }
    }
}
