import SwiftUI

extension TableInfo: @retroactive Identifiable {
    public var id: String { name }
}

/// Pure selection logic, unit-tested independent of SwiftUI.
struct TableSelectionHelper {
    let config: TransferConfigModel
    func toggle(_ name: String) {
        if config.selectedTables.contains(name) { config.selectedTables.remove(name) }
        else { config.selectedTables.insert(name) }
    }
    func selectAll(_ names: [String]) { config.selectedTables = Set(names) }
    func selectNone() { config.selectedTables = [] }
}

struct TablesView: View {
    @Bindable var config: TransferConfigModel
    @State private var inspect: InspectModel

    init(config: TransferConfigModel, engine: EngineService) {
        self._config = Bindable(config)
        self._inspect = State(initialValue: InspectModel(engine: engine))
    }

    private var helper: TableSelectionHelper { TableSelectionHelper(config: config) }

    var body: some View {
        VStack(alignment: .leading) {
            HStack {
                Button("Refresh") { Task { await inspect.load(config: config) } }
                Button("Select All") { helper.selectAll(inspect.tables.map(\.name)) }
                Button("Select None") { helper.selectNone() }
                if inspect.loading { ProgressView().controlSize(.small) }
                Spacer()
                Text("\(config.selectedTables.count) selected").foregroundStyle(.secondary)
            }
            .padding(.horizontal)

            if let error = inspect.error {
                Text(error).foregroundStyle(.red).padding(.horizontal)
            }

            Table(inspect.tables) {
                TableColumn("") { t in
                    Toggle("", isOn: Binding(
                        get: { config.selectedTables.contains(t.name) },
                        set: { _ in helper.toggle(t.name) }
                    )).labelsHidden()
                }.width(28)
                TableColumn("Table", value: \.name)
                TableColumn("Rows") { t in Text("\(t.rows)") }
                TableColumn("Size (MB)") { t in Text(String(format: "%.2f", t.sizeMb)) }
            }
        }
        .navigationTitle("Tables")
        .task { if inspect.tables.isEmpty { await inspect.load(config: config) } }
    }
}
