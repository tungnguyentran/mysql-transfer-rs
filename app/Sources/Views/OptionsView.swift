import SwiftUI

struct OptionsView: View {
    @Bindable var config: TransferConfigModel

    var body: some View {
        Form {
            Section("Performance") {
                TextField("Chunk size (rows)", text: $config.chunkSizeText)
                TextField("Workers", text: $config.workersText)
            }
            Section("Write mode") {
                Toggle("Drop & recreate destination tables", isOn: $config.dropExisting)
                Toggle("Truncate tables before insert", isOn: $config.truncate)
                Toggle("Incremental / delta sync", isOn: $config.incremental)
                if config.incremental {
                    TextField("Incremental column", text: $config.incrementalColumn)
                }
            }
            Section("Schema objects") {
                Toggle("Include views", isOn: $config.includeViews)
                Toggle("Include routines (procs & functions)", isOn: $config.includeRoutines)
                Toggle("Include triggers", isOn: $config.includeTriggers)
            }
            Section {
                Toggle("Dry run (preview, no writes)", isOn: $config.dryRun)
            }
        }
        .formStyle(.grouped)
        .navigationTitle("Options")
    }
}
