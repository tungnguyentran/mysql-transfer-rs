import SwiftUI

struct RootView: View {
    var body: some View {
        NavigationSplitView {
            List {
                Label("Connections", systemImage: "network")
                Label("Options", systemImage: "slider.horizontal.3")
                Label("Tables", systemImage: "tablecells")
                Label("Transfer", systemImage: "arrow.left.arrow.right")
                Label("Diff", systemImage: "doc.on.doc")
            }
            .navigationTitle("MySQL Transfer")
        } detail: {
            Text("Select a section")
                .foregroundStyle(.secondary)
        }
    }
}
