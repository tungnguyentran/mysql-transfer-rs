import SwiftUI

@Observable
@MainActor
final class TransferRunner {
    private let engine: EngineService
    var progress = TransferProgressModel()
    var runError: String?

    init(engine: EngineService) { self.engine = engine }

    func run(config: TransferConfigModel, schema: Bool, data: Bool) async {
        progress.reset()
        progress.running = true
        runError = nil
        defer { progress.running = false }
        let bridge = ListenerBridge(model: progress)
        do {
            _ = try await engine.transfer(config.toFFI(), schema: schema, data: data,
                                          listener: bridge)
        } catch {
            runError = String(describing: error)
        }
    }
}

struct TransferView: View {
    @Bindable var config: TransferConfigModel
    @State private var runner: TransferRunner

    init(config: TransferConfigModel, engine: EngineService) {
        self._config = Bindable(config)
        self._runner = State(initialValue: TransferRunner(engine: engine))
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Button("Transfer") { Task { await runner.run(config: config, schema: true, data: true) } }
                Button("Schema only") { Task { await runner.run(config: config, schema: true, data: false) } }
                Button("Data only") { Task { await runner.run(config: config, schema: false, data: true) } }
                if runner.progress.running { ProgressView().controlSize(.small) }
            }
            .disabled(runner.progress.running)
            .padding(.horizontal)

            if let err = runner.runError {
                Text(err).foregroundStyle(.red).padding(.horizontal)
            }

            List(runner.progress.orderedTables, id: \.self) { name in
                let p = runner.progress.perTable[name]
                VStack(alignment: .leading, spacing: 2) {
                    HStack {
                        Text(name).font(.body.monospaced())
                        Spacer()
                        if let p { Text("\(p.done)/\(p.total)").foregroundStyle(.secondary) }
                        if let e = p?.error { Text("✗ \(e)").foregroundStyle(.red) }
                    }
                    ProgressView(value: p?.fraction ?? 0)
                }
            }
            .frame(minHeight: 160)

            if let s = runner.progress.summary {
                GroupBox("Summary") {
                    Text("Total rows: \(s.totalRows)   Errors: \(s.errors)   " +
                         "Time: \(String(format: "%.1f", s.elapsedSecs))s   " +
                         "Speed: \(String(format: "%.0f", s.rowsPerSec)) rows/s")
                }
                .padding(.horizontal)
            }

            DisclosureGroup("Log") {
                ScrollView {
                    VStack(alignment: .leading) {
                        ForEach(Array(runner.progress.logLines.enumerated()), id: \.offset) { _, line in
                            Text(line).font(.caption.monospaced())
                        }
                    }.frame(maxWidth: .infinity, alignment: .leading)
                }.frame(height: 120)
            }
            .padding(.horizontal)
        }
        .navigationTitle("Transfer")
    }
}
