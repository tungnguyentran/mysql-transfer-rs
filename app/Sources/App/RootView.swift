import SwiftUI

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
    }
}
