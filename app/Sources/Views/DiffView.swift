import SwiftUI

struct DiffView: View {
    @Bindable var config: TransferConfigModel
    @State private var model: DiffModel

    init(config: TransferConfigModel, engine: EngineService) {
        self._config = Bindable(config)
        self._model = State(initialValue: DiffModel(engine: engine))
    }

    var body: some View {
        VStack(alignment: .leading) {
            HStack {
                Button("Refresh") { Task { await model.load(config: config) } }
                if model.loading { ProgressView().controlSize(.small) }
            }.padding(.horizontal)

            if let error = model.error {
                Text(error).foregroundStyle(.red).padding(.horizontal)
            }

            if let diff = model.diff {
                List {
                    Section("Missing at destination (\(diff.sourceOnly.count))") {
                        ForEach(diff.sourceOnly, id: \.self) { Text($0).foregroundStyle(.orange) }
                    }
                    Section("Extra at destination (\(diff.destOnly.count))") {
                        ForEach(diff.destOnly, id: \.self) { Text($0).foregroundStyle(.red) }
                    }
                    Section("In both (\(diff.inBoth.count))") {
                        ForEach(diff.inBoth, id: \.self) { Text($0).foregroundStyle(.green) }
                    }
                }
            }
        }
        .navigationTitle("Diff")
        .task { if model.diff == nil { await model.load(config: config) } }
    }
}
