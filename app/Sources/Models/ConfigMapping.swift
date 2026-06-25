import Foundation

/// Convenience for code paths that have a form but want the FFI record directly.
func makeConnection(_ m: ConnectionFormModel) -> ConnectionConfig { m.toFFI() }
