import Foundation

let cfg = ConnectionConfig(
    host: "127.0.0.1", port: 1, user: "x", password: "x",
    database: "x", charset: "utf8mb4",
    ssh: SshConfig(enabled: false, host: "", port: 22, user: "",
                   password: nil, keyFile: nil, keyPassword: nil)
)
let result = testConnection(cfg: cfg)
print("smoke: success=\(result.success) message=\(result.message)")
precondition(result.success == false, "expected failure connecting to 127.0.0.1:1")
print("SMOKE OK")
