import SwiftUI
import UniformTypeIdentifiers

enum AppSection: String, CaseIterable, Identifiable {
    case connections = "Connections", options = "Options", tables = "Tables",
         transfer = "Transfer", diff = "Diff"
    var id: String { rawValue }
    var icon: String {
        switch self {
        case .connections: "network"; case .options: "slider.horizontal.3"
        case .tables: "tablecells"; case .transfer: "arrow.left.arrow.right"
        case .diff: "doc.on.doc"
        }
    }
}

struct RootView: View {
    @State private var selection: AppSection? = .connections
    @State private var config = TransferConfigModel()
    @State private var engine = EngineService()

    @State private var importing = false
    @State private var exporting = false
    @State private var ioError: String?

    var body: some View {
        NavigationSplitView {
            List(AppSection.allCases, selection: $selection) { s in
                Label(s.rawValue, systemImage: s.icon).tag(s)
            }
            .navigationTitle("MySQL Transfer")
        } detail: {
            switch selection {
            case .connections:
                ConnectionsView(config: config, engine: engine)
            case .options:
                OptionsView(config: config)
            case .tables:
                TablesView(config: config, engine: engine)
            case .transfer:
                TransferView(config: config, engine: engine)
            case .diff:
                DiffView(config: config, engine: engine)
            case .none:
                Text("Select a section")
                    .foregroundStyle(.secondary)
            }
        }
        .toolbar {
            ToolbarItem { Button("Load") { importing = true } }
            ToolbarItem { Button("Save") { exporting = true } }
        }
        .fileImporter(isPresented: $importing, allowedContentTypes: [.yaml]) { result in
            if case .success(let url) = result {
                do { try ConfigYaml.load(url, into: config) } catch { ioError = "\(error)" }
            }
        }
        .fileExporter(
            isPresented: $exporting,
            document: YamlDocument(config: config),
            contentType: .yaml,
            defaultFilename: "config"
        ) { _ in }
        .alert("Config error", isPresented: .constant(ioError != nil)) {
            Button("OK") { ioError = nil }
        } message: { Text(ioError ?? "") }
    }
}
