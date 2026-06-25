import Foundation

@Observable
final class ConnectionFormModel: Identifiable {
    let id = UUID()
    var host = ""
    var portText = "3306"
    var user = ""
    var password = ""
    var database = ""
    var charset = "utf8mb4"
    var sshEnabled = false
    var sshHost = ""
    var sshPortText = "22"
    var sshUser = ""
    var sshPassword = ""
    var sshKeyFile = ""

    func toFFI() -> ConnectionConfig {
        ConnectionConfig(
            host: host,
            port: UInt16(portText) ?? 3306,
            user: user,
            password: password,
            database: database,
            charset: charset.isEmpty ? "utf8mb4" : charset,
            ssh: SshConfig(
                enabled: sshEnabled,
                host: sshHost,
                port: UInt16(sshPortText) ?? 22,
                user: sshUser,
                password: sshPassword.isEmpty ? nil : sshPassword,
                keyFile: sshKeyFile.isEmpty ? nil : sshKeyFile,
                keyPassword: nil
            )
        )
    }
}
