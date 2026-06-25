import Foundation
import UniformTypeIdentifiers
import SwiftUI
import Yams

enum ConfigYaml {
    static func save(_ m: TransferConfigModel, to url: URL) throws {
        let dict: [String: Any] = [
            "source": connDict(m.source),
            "destination": connDict(m.dest),
            "options": [
                "tables": Array(m.selectedTables).sorted(),
                "exclude_tables": m.excludeTables,
                "chunk_size": Int(m.chunkSizeText) ?? 10000,
                "workers": Int(m.workersText) ?? 4,
                "drop_existing": m.dropExisting,
                "truncate": m.truncate,
                "incremental": m.incremental,
                "incremental_column": m.incrementalColumn,
                "include_views": m.includeViews,
                "include_routines": m.includeRoutines,
                "include_triggers": m.includeTriggers,
                "dry_run": m.dryRun,
            ] as [String: Any],
        ]
        let yaml = try Yams.dump(object: dict)
        try yaml.write(to: url, atomically: true, encoding: .utf8)
    }

    static func load(_ url: URL, into m: TransferConfigModel) throws {
        let text = try String(contentsOf: url, encoding: .utf8)
        guard let root = try Yams.load(yaml: text) as? [String: Any] else { return }
        if let s = root["source"] as? [String: Any] { applyConn(s, to: m.source) }
        let destDict = (root["destination"] as? [String: Any]) ?? (root["dest"] as? [String: Any])
        if let d = destDict { applyConn(d, to: m.dest) }
        if let o = root["options"] as? [String: Any] {
            if let v = o["tables"] as? [String] { m.selectedTables = Set(v) }
            if let v = o["exclude_tables"] as? [String] { m.excludeTables = v }
            if let v = o["chunk_size"] { m.chunkSizeText = "\(v)" }
            if let v = o["workers"] { m.workersText = "\(v)" }
            if let v = o["drop_existing"] as? Bool { m.dropExisting = v }
            if let v = o["truncate"] as? Bool { m.truncate = v }
            if let v = o["incremental"] as? Bool { m.incremental = v }
            if let v = o["incremental_column"] as? String { m.incrementalColumn = v }
            if let v = o["include_views"] as? Bool { m.includeViews = v }
            if let v = o["include_routines"] as? Bool { m.includeRoutines = v }
            if let v = o["include_triggers"] as? Bool { m.includeTriggers = v }
            if let v = o["dry_run"] as? Bool { m.dryRun = v }
        }
    }

    private static func connDict(_ f: ConnectionFormModel) -> [String: Any] {
        var d: [String: Any] = [
            "host": f.host, "port": Int(f.portText) ?? 3306, "user": f.user,
            "password": f.password, "database": f.database, "charset": f.charset,
        ]
        if f.sshEnabled {
            var ssh: [String: Any] = [
                "enabled": true, "host": f.sshHost,
                "port": Int(f.sshPortText) ?? 22, "user": f.sshUser,
            ]
            if !f.sshPassword.isEmpty { ssh["password"] = f.sshPassword }
            if !f.sshKeyFile.isEmpty { ssh["key_file"] = f.sshKeyFile }
            d["ssh"] = ssh
        }
        return d
    }

    private static func applyConn(_ d: [String: Any], to f: ConnectionFormModel) {
        if let v = d["host"] as? String { f.host = v }
        if let v = d["port"] { f.portText = "\(v)" }
        if let v = d["user"] as? String { f.user = v }
        if let v = d["password"] as? String { f.password = v }
        if let v = d["database"] as? String { f.database = v }
        if let v = d["charset"] as? String { f.charset = v }
        if let ssh = d["ssh"] as? [String: Any] {
            f.sshEnabled = (ssh["enabled"] as? Bool) ?? true
            if let v = ssh["host"] as? String { f.sshHost = v }
            if let v = ssh["port"] { f.sshPortText = "\(v)" }
            if let v = ssh["user"] as? String { f.sshUser = v }
            if let v = ssh["password"] as? String { f.sshPassword = v }
            if let v = ssh["key_file"] as? String { f.sshKeyFile = v }
        }
    }
}

// MARK: - FileDocument for .fileExporter

struct YamlDocument: FileDocument {
    static var readableContentTypes: [UTType] { [.yaml] }
    let text: String

    init(config: TransferConfigModel) {
        let tmp = URL(fileURLWithPath: NSTemporaryDirectory())
            .appendingPathComponent("export-\(UUID()).yaml")
        try? ConfigYaml.save(config, to: tmp)
        text = (try? String(contentsOf: tmp, encoding: .utf8)) ?? ""
    }

    init(configuration: ReadConfiguration) throws { text = "" }

    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        FileWrapper(regularFileWithContents: Data(text.utf8))
    }
}
